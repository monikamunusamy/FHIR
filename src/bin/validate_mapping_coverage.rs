use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const QUESTIONNAIRE_PATH: &str = "questionnaires/clinical_packet_questionnaire.json";
const MAPPING_PATH: &str = "mapping/pdf_fhir_mapping.json";
const LATEST_RUN_PATH: &str = "rendered_forms/id_date_batch/latest_run.json";

fn main() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let questionnaire = read_json(&repo.join(QUESTIONNAIRE_PATH));
    let mapping = read_json(&repo.join(MAPPING_PATH));
    let latest_run = latest_run_dir(&repo);
    let first_response = first_response_file(&repo.join(&latest_run).join("fhir_responses"));
    let response = read_json(&first_response);

    let schema_paths = questionnaire_answer_paths(&questionnaire);
    let response_paths = response_answer_paths(&response);
    let mapping_paths = mapping_fhir_paths(&mapping);
    let mapping_ids = mapping_field_ids(&mapping);

    let mapping_unknown_schema: BTreeSet<_> =
        mapping_paths.difference(&schema_paths).cloned().collect();
    let schema_not_mapped: BTreeSet<_> = schema_paths.difference(&mapping_paths).cloned().collect();
    let response_not_mapped: BTreeSet<_> =
        response_paths.difference(&mapping_paths).cloned().collect();
    let duplicate_ids = duplicate_mapping_ids(&mapping);
    let coordinate_errors = coordinate_errors(&mapping);

    let passed = mapping_unknown_schema.is_empty()
        && duplicate_ids.is_empty()
        && coordinate_errors.is_empty()
        && response_not_mapped.is_empty();

    let report = json!({
        "result": if passed { "PASS" } else { "FAIL" },
        "questionnaire": QUESTIONNAIRE_PATH,
        "mapping": MAPPING_PATH,
        "latest_run": latest_run,
        "sample_response": first_response,
        "schema_answer_paths": schema_paths.len(),
        "response_answer_paths": response_paths.len(),
        "mapped_fhir_paths": mapping_paths.len(),
        "mapping_field_ids": mapping_ids.len(),
        "mapping_paths_unknown_in_schema": mapping_unknown_schema,
        "schema_paths_not_mapped": schema_not_mapped,
        "response_paths_not_mapped": response_not_mapped,
        "duplicate_mapping_ids": duplicate_ids,
        "coordinate_errors": coordinate_errors,
    });

    let out_json = repo.join(&latest_run).join("mapping_coverage_report.json");
    let out_md = repo.join(&latest_run).join("mapping_coverage_summary.md");
    fs::write(
        &out_json,
        serde_json::to_string_pretty(&report).expect("failed to serialize mapping report"),
    )
    .expect("failed to write mapping report");
    fs::write(&out_md, mapping_markdown(&report)).expect("failed to write mapping summary");

    println!(
        "Mapping coverage validation: {}",
        report
            .get("result")
            .and_then(Value::as_str)
            .unwrap_or("UNKNOWN")
    );
    println!("Report: {}", out_json.display());
    println!("Summary: {}", out_md.display());
}

fn latest_run_dir(repo: &Path) -> PathBuf {
    let latest = read_json(&repo.join(LATEST_RUN_PATH));
    latest
        .get("run_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .expect("latest_run.json does not contain run_dir")
}

fn first_response_file(response_dir: &Path) -> PathBuf {
    let mut files = Vec::new();
    for entry in fs::read_dir(response_dir)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", response_dir.display()))
    {
        let path = entry.expect("failed to read directory entry").path();
        if path.extension().and_then(|value| value.to_str()) == Some("json") {
            files.push(path);
        }
    }
    files.sort();
    files
        .into_iter()
        .next()
        .expect("no FHIR response JSON files found")
}

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()))
}

fn questionnaire_answer_paths(questionnaire: &Value) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    if let Some(items) = questionnaire.get("item").and_then(Value::as_array) {
        collect_questionnaire_paths(items, "", &mut paths);
    }
    paths
}

fn collect_questionnaire_paths(items: &[Value], prefix: &str, paths: &mut BTreeSet<String>) {
    for item in items {
        let Some(link_id) = item.get("linkId").and_then(Value::as_str) else {
            continue;
        };
        let path = if prefix.is_empty() {
            link_id.to_string()
        } else {
            format!("{prefix}.{link_id}")
        };
        if item.get("type").and_then(Value::as_str) == Some("group") {
            if let Some(children) = item.get("item").and_then(Value::as_array) {
                collect_questionnaire_paths(children, &path, paths);
            }
        } else {
            paths.insert(path);
        }
    }
}

fn response_answer_paths(response: &Value) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    if let Some(items) = response.get("item").and_then(Value::as_array) {
        collect_response_paths(items, "", &mut paths);
    }
    paths
}

fn collect_response_paths(items: &[Value], prefix: &str, paths: &mut BTreeSet<String>) {
    for item in items {
        let Some(link_id) = item.get("linkId").and_then(Value::as_str) else {
            continue;
        };
        let path = if prefix.is_empty() {
            link_id.to_string()
        } else {
            format!("{prefix}.{link_id}")
        };
        if item.get("answer").is_some() {
            paths.insert(path.clone());
        }
        if let Some(children) = item.get("item").and_then(Value::as_array) {
            collect_response_paths(children, &path, paths);
        }
    }
}

fn mapping_fhir_paths(mapping: &Value) -> BTreeSet<String> {
    mapping_fields(mapping)
        .into_iter()
        .filter_map(|field| {
            field
                .get("fhirLinkId")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect()
}

fn mapping_field_ids(mapping: &Value) -> BTreeSet<String> {
    mapping_fields(mapping)
        .into_iter()
        .filter_map(|field| field.get("id").and_then(Value::as_str).map(str::to_string))
        .collect()
}

fn duplicate_mapping_ids(mapping: &Value) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut duplicates = BTreeSet::new();
    for field in mapping_fields(mapping) {
        if let Some(id) = field.get("id").and_then(Value::as_str) {
            if !seen.insert(id.to_string()) {
                duplicates.insert(id.to_string());
            }
        }
    }
    duplicates.into_iter().collect()
}

fn coordinate_errors(mapping: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    for field in mapping_fields(mapping) {
        let id = field
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("<missing-id>");
        let x = field.get("x").and_then(Value::as_f64).unwrap_or(-1.0);
        let y = field.get("y").and_then(Value::as_f64).unwrap_or(-1.0);
        let width = field.get("width").and_then(Value::as_f64).unwrap_or(-1.0);
        if !(0.0..=595.0).contains(&x) || !(0.0..=842.0).contains(&y) || width <= 0.0 {
            errors.push(format!("{id}: invalid x={x}, y={y}, width={width}"));
        }
    }
    errors
}

fn mapping_fields(mapping: &Value) -> Vec<&Value> {
    let mut fields = Vec::new();
    if let Some(pages) = mapping.get("pages").and_then(Value::as_array) {
        for page in pages {
            if let Some(page_fields) = page.get("fields").and_then(Value::as_array) {
                fields.extend(page_fields);
            }
        }
    }
    fields
}

fn mapping_markdown(report: &Value) -> String {
    let mut text = String::new();
    text.push_str("# Mapping Coverage Validation\n\n");
    text.push_str(&format!(
        "- Result: {}\n",
        report
            .get("result")
            .and_then(Value::as_str)
            .unwrap_or("UNKNOWN")
    ));
    text.push_str(&format!(
        "- Schema answer paths: {}\n",
        report
            .get("schema_answer_paths")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Response answer paths checked: {}\n",
        report
            .get("response_answer_paths")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Mapped FHIR paths: {}\n",
        report
            .get("mapped_fhir_paths")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Unknown mapped paths: {}\n",
        report
            .get("mapping_paths_unknown_in_schema")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    ));
    text.push_str(&format!(
        "- Response paths not mapped: {}\n",
        report
            .get("response_paths_not_mapped")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    ));
    text.push_str(&format!(
        "- Coordinate errors: {}\n",
        report
            .get("coordinate_errors")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    ));
    text.push_str("\nThe mapping validator checks that the visual PDF field placement file is traceable to FHIR linkIds and usable by the mapping editor.\n");
    text
}
