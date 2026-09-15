use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;

const LATEST_RUN_PATH: &str = "rendered_forms/id_date_batch/latest_run.json";
const PROMPTS_PATH: &str = "prompts/vlm_field_prompts.json";
const MAPPING_PATH: &str = "mapping/pdf_fhir_mapping.json";
const PDF_PAGE_WIDTH_PT: f64 = 595.276;
const PDF_PAGE_HEIGHT_PT: f64 = 841.89;

#[derive(Debug, Deserialize)]
struct PromptFile {
    fields: Vec<FieldPrompt>,
}

#[derive(Debug, Clone, Deserialize)]
struct FieldPrompt {
    field: String,
    #[serde(rename = "fhirPath")]
    fhir_path: String,
    page: u8,
    #[serde(rename = "type")]
    value_type: String,
    prompt: String,
}

#[derive(Debug, Deserialize)]
struct PdfMapping {
    pages: Vec<MappingPage>,
}

#[derive(Debug, Deserialize)]
struct MappingPage {
    #[serde(rename = "pageIndex")]
    page_index: u8,
    fields: Vec<MappingField>,
}

#[derive(Debug, Clone, Deserialize)]
struct MappingField {
    #[serde(rename = "fhirLinkId")]
    fhir_link_id: String,
    x: f64,
    y: f64,
    width: f64,
}

#[derive(Debug)]
struct Config {
    run_dir: PathBuf,
    model: String,
    execute: bool,
    case_limit: Option<usize>,
    field_limit: Option<usize>,
}

fn main() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let config = parse_args(&repo);
    let run_dir = absolute_or_repo(&repo, &config.run_dir);
    let prompt_file: PromptFile = read_json(&repo.join(PROMPTS_PATH));
    let mapping_fields = read_mapping_fields(&repo.join(MAPPING_PATH));

    let mut fields = prompt_file.fields;
    if let Some(limit) = config.field_limit {
        fields.truncate(limit);
    }

    let model_slug = safe_filename(&config.model);
    let out_dir = run_dir
        .join("vlm_extraction")
        .join("model_runs")
        .join(&model_slug);
    let images_dir = out_dir.join("page_images");
    let crops_dir = out_dir.join("field_crops");
    let predictions_dir = out_dir.join("predictions");

    let cases = case_pdf_files(&run_dir, config.case_limit);
    write_prompt_plan(&out_dir, &config, &cases, &fields);

    if !config.execute {
        fs::create_dir_all(&images_dir).expect("failed to create VLM image directory");
        fs::create_dir_all(&crops_dir).expect("failed to create VLM crop directory");
        fs::create_dir_all(&predictions_dir).expect("failed to create VLM predictions directory");
        write_dry_run_summary(&out_dir, &config, cases.len(), fields.len());
        println!("VLM extraction plan created in {}", out_dir.display());
        println!("Dry-run mode only. Add --execute to call local Ollama.");
        return;
    }

    clear_generated_dir(&images_dir, "VLM image");
    clear_generated_dir(&crops_dir, "VLM crop");
    clear_generated_dir(&predictions_dir, "VLM prediction");

    let mut run_rows = Vec::new();
    for case_pdf in cases {
        let case_key = case_pdf
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown_case")
            .to_string();
        let case_image_dir = images_dir.join(&case_key);
        let case_crop_dir = crops_dir.join(&case_key);
        fs::create_dir_all(&case_image_dir).expect("failed to create case image directory");
        fs::create_dir_all(&case_crop_dir).expect("failed to create case crop directory");
        render_needed_pages(&case_pdf, &case_image_dir, &needed_pages(&fields));

        let mut predictions: BTreeMap<String, Value> = BTreeMap::new();
        let mut field_reports = Vec::new();
        for field in &fields {
            let page_image_path = rendered_page_path(&case_image_dir, field.page);
            let prompt_image_path = mapping_fields
                .get(&field.fhir_path)
                .and_then(|mapping| {
                    crop_for_field(&page_image_path, &case_crop_dir, field, mapping).ok()
                })
                .unwrap_or(page_image_path);
            let response = ask_ollama(&config.model, &prompt_image_path, &field.prompt)
                .unwrap_or_else(|err| format!("ERROR: {err}"));
            let normalized = normalize_answer(&response, &field.value_type);
            predictions.insert(field.fhir_path.clone(), normalized.clone());
            field_reports.push(json!({
                "field": field.field,
                "fhirPath": field.fhir_path,
                "page": field.page,
                "prompt": field.prompt,
                "image": prompt_image_path,
                "raw_response": response,
                "normalized_prediction": normalized,
            }));
        }

        let prediction_doc = json!({
            "case": case_key,
            "model": config.model,
            "prediction_source": "ollama_visual_language_model",
            "values": predictions,
            "field_reports": field_reports,
        });
        let prediction_path = predictions_dir.join(format!("{case_key}.json"));
        fs::write(
            &prediction_path,
            serde_json::to_string_pretty(&prediction_doc).expect("failed to serialize prediction"),
        )
        .expect("failed to write prediction JSON");
        run_rows.push(json!({
            "case": case_key,
            "prediction_file": prediction_path,
        }));
    }

    let run_report = json!({
        "run_dir": run_dir,
        "model": config.model,
        "execute": config.execute,
        "cases": run_rows,
        "predictions_dir": predictions_dir,
        "benchmark_command": "cargo run --bin benchmark_extraction_rust <run_dir> <predictions_dir>",
    });
    fs::write(
        out_dir.join("vlm_extraction_run_report.json"),
        serde_json::to_string_pretty(&run_report).expect("failed to serialize VLM run report"),
    )
    .expect("failed to write VLM run report");

    println!("VLM extraction completed: {}", out_dir.display());
    println!("Predictions: {}", predictions_dir.display());
    println!(
        "Benchmark next: cargo run --bin benchmark_extraction_rust {} {}",
        config.run_dir.display(),
        predictions_dir.display()
    );
}

fn parse_args(repo: &Path) -> Config {
    let mut run_dir = latest_run_dir(repo);
    let mut model = "llava".to_string();
    let mut execute = false;
    let mut case_limit = None;
    let mut field_limit = None;

    let args: Vec<String> = env::args().skip(1).collect();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--execute" => execute = true,
            "--dry-run" => execute = false,
            "--model" => {
                index += 1;
                model = args.get(index).expect("--model needs a value").clone();
            }
            "--run-dir" => {
                index += 1;
                run_dir = PathBuf::from(args.get(index).expect("--run-dir needs a value"));
            }
            "--case-limit" => {
                index += 1;
                case_limit = Some(
                    args.get(index)
                        .expect("--case-limit needs a value")
                        .parse()
                        .expect("case limit must be a number"),
                );
            }
            "--field-limit" => {
                index += 1;
                field_limit = Some(
                    args.get(index)
                        .expect("--field-limit needs a value")
                        .parse()
                        .expect("field limit must be a number"),
                );
            }
            value => {
                run_dir = PathBuf::from(value);
            }
        }
        index += 1;
    }

    Config {
        run_dir,
        model,
        execute,
        case_limit,
        field_limit,
    }
}

fn latest_run_dir(repo: &Path) -> PathBuf {
    let latest: Value = read_json(&repo.join(LATEST_RUN_PATH));
    latest
        .get("run_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .expect("latest_run.json does not contain run_dir")
}

fn absolute_or_repo(repo: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        repo.join(path)
    }
}

fn case_pdf_files(run_dir: &Path, limit: Option<usize>) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(run_dir)
        .unwrap_or_else(|err| panic!("failed to read run directory {}: {err}", run_dir.display()))
    {
        let path = entry.expect("failed to read run directory entry").path();
        let is_pdf = path.extension().and_then(|value| value.to_str()) == Some("pdf");
        let is_case = path
            .file_name()
            .and_then(|value| value.to_str())
            .map(|name| name.starts_with("use_case_"))
            .unwrap_or(false);
        if is_pdf && is_case {
            files.push(path);
        }
    }
    files.sort();
    if let Some(limit) = limit {
        files.truncate(limit);
    }
    files
}

fn read_mapping_fields(path: &Path) -> BTreeMap<String, MappingField> {
    let mapping: PdfMapping = read_json(path);
    let mut out = BTreeMap::new();
    for page in mapping.pages {
        for field in page.fields {
            let expected_page = page.page_index + 1;
            let key = field.fhir_link_id.clone();
            let _ = expected_page;
            out.insert(key, field);
        }
    }
    out
}

fn needed_pages(fields: &[FieldPrompt]) -> BTreeSet<u8> {
    fields.iter().map(|field| field.page).collect()
}

fn render_needed_pages(pdf_path: &Path, image_dir: &Path, pages: &BTreeSet<u8>) {
    for page in pages {
        let expected = rendered_page_path(image_dir, *page);
        if expected.exists() {
            continue;
        }
        let prefix = image_dir.join(format!("page_{page}"));
        let status = Command::new("pdftoppm")
            .arg("-png")
            .arg("-r")
            .arg("180")
            .arg("-f")
            .arg(page.to_string())
            .arg("-l")
            .arg(page.to_string())
            .arg(pdf_path)
            .arg(&prefix)
            .status()
            .unwrap_or_else(|err| panic!("failed to run pdftoppm: {err}"));
        if !status.success() {
            panic!("pdftoppm failed for {}", pdf_path.display());
        }
        let generated = image_dir.join(format!("page_{page}-{page}.png"));
        if generated.exists() && generated != expected {
            fs::rename(&generated, &expected).expect("failed to rename rendered page image");
        }
    }
}

fn rendered_page_path(image_dir: &Path, page: u8) -> PathBuf {
    image_dir.join(format!("page_{page}.png"))
}

fn crop_for_field(
    page_image_path: &Path,
    case_crop_dir: &Path,
    field: &FieldPrompt,
    mapping: &MappingField,
) -> Result<PathBuf, String> {
    let crop_path = case_crop_dir.join(format!("{}_crop.png", safe_filename(&field.field)));

    let image = printpdf::image_crate::io::Reader::open(page_image_path)
        .map_err(|err| {
            format!(
                "failed to open page image {}: {err}",
                page_image_path.display()
            )
        })?
        .decode()
        .map_err(|err| {
            format!(
                "failed to decode page image {}: {err}",
                page_image_path.display()
            )
        })?;
    let image_width = image.width() as f64;
    let image_height = image.height() as f64;
    let scale_x = image_width / PDF_PAGE_WIDTH_PT;
    let scale_y = image_height / PDF_PAGE_HEIGHT_PT;

    let profile = crop_profile(field);

    let x0 = ((mapping.x - profile.pad_left_pt) * scale_x)
        .max(0.0)
        .floor() as u32;
    let y0 = ((mapping.y - profile.pad_y_pt) * scale_y).max(0.0).floor() as u32;
    let x1 = ((mapping.x + mapping.width + profile.pad_right_pt) * scale_x)
        .min(image_width)
        .ceil() as u32;
    let y1 = ((mapping.y + profile.height_pt + profile.pad_y_pt) * scale_y)
        .min(image_height)
        .ceil() as u32;
    let width = x1.saturating_sub(x0).max(1);
    let height = y1.saturating_sub(y0).max(1);

    let crop = image.crop_imm(x0, y0, width, height);
    crop.save(&crop_path)
        .map_err(|err| format!("failed to save crop {}: {err}", crop_path.display()))?;
    Ok(crop_path)
}

#[derive(Clone, Copy)]
struct CropProfile {
    height_pt: f64,
    pad_left_pt: f64,
    pad_right_pt: f64,
    pad_y_pt: f64,
}

fn crop_profile(field: &FieldPrompt) -> CropProfile {
    match field.field.as_str() {
        "op_date" => CropProfile {
            height_pt: 18.0,
            pad_left_pt: 34.0,
            pad_right_pt: 78.0,
            pad_y_pt: 6.0,
        },
        "program_number" => CropProfile {
            height_pt: 13.0,
            pad_left_pt: 4.0,
            pad_right_pt: 8.0,
            pad_y_pt: 3.0,
        },
        "left_contact" | "right_contact" => CropProfile {
            height_pt: 12.0,
            pad_left_pt: 4.0,
            pad_right_pt: 6.0,
            pad_y_pt: 3.0,
        },
        "moca" | "mattis" | "bdi_ii" | "fog_q" => CropProfile {
            height_pt: 12.0,
            pad_left_pt: 6.0,
            pad_right_pt: 12.0,
            pad_y_pt: 3.0,
        },
        _ => {
            let height_pt = match field.value_type.as_str() {
                "boolean" => 22.0,
                "integer" | "decimal" | "time" | "date" => 28.0,
                _ => 30.0,
            };
            let (pad_left_pt, pad_right_pt) = match field.value_type.as_str() {
                "boolean" => (14.0, 26.0),
                "integer" => (22.0, 42.0),
                "time" => (28.0, 58.0),
                "date" => (34.0, 78.0),
                _ => (34.0, 82.0),
            };
            CropProfile {
                height_pt,
                pad_left_pt,
                pad_right_pt,
                pad_y_pt: 16.0,
            }
        }
    }
}

fn clear_generated_dir(path: &Path, label: &str) {
    if path.exists() {
        fs::remove_dir_all(path).unwrap_or_else(|err| {
            panic!(
                "failed to clear stale {label} directory {}: {err}",
                path.display()
            )
        });
    }
    fs::create_dir_all(path).unwrap_or_else(|err| {
        panic!(
            "failed to create {label} directory {}: {err}",
            path.display()
        )
    });
}

fn safe_filename(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn ask_ollama(model: &str, image_path: &Path, question: &str) -> Result<String, String> {
    let image = fs::read(image_path)
        .map_err(|err| format!("failed to read image {}: {err}", image_path.display()))?;
    let prompt = format!(
        "{}\n\nReturn only the answer. Do not explain. Do not include markdown.",
        question
    );
    let body = json!({
        "model": model,
        "prompt": prompt,
        "images": [base64_encode(&image)],
        "stream": false,
        "options": {
            "temperature": 0.0
        }
    });
    let body_text = serde_json::to_string(&body).expect("failed to serialize Ollama request");
    let mut stream = TcpStream::connect("127.0.0.1:11434")
        .map_err(|err| format!("could not connect to Ollama at 127.0.0.1:11434: {err}"))?;
    let request = format!(
        "POST /api/generate HTTP/1.1\r\nHost: 127.0.0.1:11434\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body_text.len(),
        body_text
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|err| format!("failed to send Ollama request: {err}"))?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|err| format!("failed to read Ollama response: {err}"))?;
    let (_, body) = response
        .split_once("\r\n\r\n")
        .ok_or_else(|| "invalid HTTP response from Ollama".to_string())?;
    let json_start = body
        .find('{')
        .ok_or_else(|| format!("Ollama response body did not contain JSON: {body}"))?;
    let response_json: Value = serde_json::from_str(&body[json_start..])
        .map_err(|err| format!("failed to parse Ollama JSON response: {err}; body={body}"))?;
    if let Some(error) = response_json.get("error").and_then(Value::as_str) {
        return Err(error.to_string());
    }
    response_json
        .get("response")
        .and_then(Value::as_str)
        .map(|value| value.trim().to_string())
        .ok_or_else(|| format!("Ollama response missing response text: {response_json}"))
}

fn normalize_answer(answer: &str, value_type: &str) -> Value {
    let cleaned = answer
        .trim()
        .trim_matches('"')
        .trim_matches('`')
        .replace(',', ".");
    match value_type {
        "integer" => first_number(&cleaned)
            .and_then(|number| number.parse::<i64>().ok())
            .map(Value::from)
            .unwrap_or_else(|| Value::String(cleaned)),
        "decimal" => first_decimal(&cleaned)
            .and_then(|number| number.parse::<f64>().ok())
            .map(|number| json!(number))
            .unwrap_or_else(|| Value::String(cleaned)),
        "boolean" => {
            let lower = cleaned.to_lowercase();
            if ["true", "yes", "ja", "checked", "tick"]
                .iter()
                .any(|needle| lower.contains(needle))
            {
                Value::Bool(true)
            } else if ["false", "no", "nein", "unchecked"]
                .iter()
                .any(|needle| lower.contains(needle))
            {
                Value::Bool(false)
            } else {
                Value::String(cleaned)
            }
        }
        _ => Value::String(cleaned),
    }
}

fn first_number(text: &str) -> Option<String> {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() || (ch == '-' && out.is_empty()) {
            out.push(ch);
        } else if !out.is_empty() {
            break;
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

fn first_decimal(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut seen_dot = false;
    for ch in text.chars() {
        if ch.is_ascii_digit() || (ch == '-' && out.is_empty()) {
            out.push(ch);
        } else if ch == '.' && !seen_dot && !out.is_empty() {
            seen_dot = true;
            out.push(ch);
        } else if !out.is_empty() {
            break;
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut index = 0;
    while index < bytes.len() {
        let b0 = bytes[index];
        let b1 = if index + 1 < bytes.len() {
            bytes[index + 1]
        } else {
            0
        };
        let b2 = if index + 2 < bytes.len() {
            bytes[index + 2]
        } else {
            0
        };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0b0000_0011) << 4) | (b1 >> 4)) as usize] as char);
        if index + 1 < bytes.len() {
            out.push(TABLE[(((b1 & 0b0000_1111) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if index + 2 < bytes.len() {
            out.push(TABLE[(b2 & 0b0011_1111) as usize] as char);
        } else {
            out.push('=');
        }
        index += 3;
    }
    out
}

fn write_prompt_plan(out_dir: &Path, config: &Config, cases: &[PathBuf], fields: &[FieldPrompt]) {
    let plan = json!({
        "mode": if config.execute { "execute_ollama" } else { "dry_run" },
        "model": config.model,
        "case_count": cases.len(),
        "field_count": fields.len(),
        "cases": cases,
        "fields": fields.iter().map(|field| json!({
            "field": field.field,
            "fhirPath": field.fhir_path,
            "page": field.page,
            "type": field.value_type,
            "prompt": field.prompt,
        })).collect::<Vec<_>>(),
    });
    fs::write(
        out_dir.join("vlm_prompt_plan.json"),
        serde_json::to_string_pretty(&plan).expect("failed to serialize VLM prompt plan"),
    )
    .expect("failed to write VLM prompt plan");
}

fn write_dry_run_summary(out_dir: &Path, config: &Config, case_count: usize, field_count: usize) {
    let mut text = String::new();
    text.push_str("# VLM/Ollama Extraction Plan\n\n");
    text.push_str(&format!("- Mode: dry run\n- Model: `{}`\n", config.model));
    text.push_str(&format!(
        "- Cases planned: {}\n- Fields per case: {}\n\n",
        case_count, field_count
    ));
    text.push_str("This plan adapts Chris's previous notebook evaluation style to this Rust/FHIR project. It asks field-level visual questions on generated page images and writes prediction JSON that can be compared against FHIR `QuestionnaireResponse` ground truth.\n\n");
    text.push_str("Execute with:\n\n");
    text.push_str("```bash\n");
    text.push_str("cargo run --bin run_vlm_extraction_rust -- --execute --model llava\n");
    text.push_str("cargo run --bin benchmark_extraction_rust rendered_forms/id_date_batch/runs/<run-id> rendered_forms/id_date_batch/runs/<run-id>/vlm_extraction/predictions\n");
    text.push_str("```\n");
    fs::write(out_dir.join("vlm_extraction_plan.md"), text)
        .expect("failed to write VLM dry-run summary");
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> T {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()))
}
