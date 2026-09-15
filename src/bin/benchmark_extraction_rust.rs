use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const LATEST_RUN_PATH: &str = "rendered_forms/id_date_batch/latest_run.json";

fn main() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = env::args().collect();
    let run_dir = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| latest_run_dir(&repo));
    let predictions_dir = args.get(2).map(PathBuf::from);
    let predicted_only = args.iter().any(|arg| arg == "--predicted-only");

    let truth_dir = repo.join(&run_dir).join("fhir_responses");
    let prediction_root = predictions_dir.as_ref().map(|path| {
        if path.is_absolute() {
            path.clone()
        } else {
            repo.join(path)
        }
    });

    let mut case_reports = Vec::new();
    let mut total_truth = 0_usize;
    let mut total_predicted = 0_usize;
    let mut total_correct = 0_usize;
    let mut missing_by_field: BTreeMap<String, usize> = BTreeMap::new();
    let mut incorrect_by_field: BTreeMap<String, usize> = BTreeMap::new();
    let mut extra_by_field: BTreeMap<String, usize> = BTreeMap::new();

    for truth_path in json_files(&truth_dir) {
        let case_key = case_key_from_truth_file(&truth_path);
        let truth_response = read_json(&truth_path);
        let truth_flat = flatten_response_answers(&truth_response);
        let predicted_flat = match &prediction_root {
            Some(root) => match read_prediction(root, &case_key) {
                Some(prediction) => prediction,
                None if predicted_only => continue,
                None => BTreeMap::new(),
            },
            None => truth_flat.clone(),
        };

        let predicted_fields: BTreeSet<String> = predicted_flat.keys().cloned().collect();
        let truth_flat = if predicted_only && prediction_root.is_some() {
            predicted_fields
                .iter()
                .filter_map(|field| {
                    truth_flat
                        .get(field)
                        .map(|value| (field.clone(), value.clone()))
                })
                .collect()
        } else {
            truth_flat
        };
        let truth_fields: BTreeSet<String> = truth_flat.keys().cloned().collect();
        let missing: Vec<String> = truth_fields
            .difference(&predicted_fields)
            .cloned()
            .collect();
        let extra: Vec<String> = predicted_fields
            .difference(&truth_fields)
            .cloned()
            .collect();
        let mut incorrect = Vec::new();
        let mut correct = 0_usize;

        for field in truth_fields.intersection(&predicted_fields) {
            if values_equal(truth_flat.get(field), predicted_flat.get(field)) {
                correct += 1;
            } else {
                incorrect.push(field.clone());
            }
        }

        for field in &missing {
            *missing_by_field.entry(field.clone()).or_insert(0) += 1;
        }
        for field in &incorrect {
            *incorrect_by_field.entry(field.clone()).or_insert(0) += 1;
        }
        for field in &extra {
            *extra_by_field.entry(field.clone()).or_insert(0) += 1;
        }

        total_truth += truth_flat.len();
        total_predicted += predicted_flat.len();
        total_correct += correct;

        case_reports.push(json!({
            "case": case_key,
            "truth_fields": truth_flat.len(),
            "predicted_fields": predicted_flat.len(),
            "correct_fields": correct,
            "missing_fields": missing,
            "incorrect_fields": incorrect,
            "extra_fields": extra,
            "precision": ratio(correct, predicted_flat.len()),
            "recall": ratio(correct, truth_flat.len()),
            "f1": f1(correct, predicted_flat.len(), truth_flat.len()),
            "exact_match": correct == truth_flat.len() && predicted_flat.len() == truth_flat.len(),
        }));
    }

    let exact_matches = case_reports
        .iter()
        .filter(|case| {
            case.get("exact_match")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .count();
    let report = json!({
        "run_dir": run_dir,
        "prediction_mode": if prediction_root.is_some() { "external_predictions" } else { "identity_baseline" },
        "predicted_only": predicted_only,
        "predictions_dir": prediction_root,
        "cases_checked": case_reports.len(),
        "truth_fields": total_truth,
        "predicted_fields": total_predicted,
        "correct_fields": total_correct,
        "precision": ratio(total_correct, total_predicted),
        "recall": ratio(total_correct, total_truth),
        "f1": f1(total_correct, total_predicted, total_truth),
        "exact_match_cases": exact_matches,
        "missing_by_field": missing_by_field,
        "incorrect_by_field": incorrect_by_field,
        "extra_by_field": extra_by_field,
        "case_reports": case_reports,
    });

    let out_json = repo.join(&run_dir).join("extraction_benchmark_report.json");
    let out_md = repo.join(&run_dir).join("extraction_benchmark_summary.md");
    fs::write(
        &out_json,
        serde_json::to_string_pretty(&report).expect("failed to serialize benchmark report"),
    )
    .expect("failed to write benchmark JSON");
    fs::write(&out_md, benchmark_markdown(&report)).expect("failed to write benchmark summary");

    println!(
        "Extraction benchmark: precision {:.3}, recall {:.3}, F1 {:.3}",
        report
            .get("precision")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        report.get("recall").and_then(Value::as_f64).unwrap_or(0.0),
        report.get("f1").and_then(Value::as_f64).unwrap_or(0.0)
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

fn json_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in
        fs::read_dir(dir).unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()))
    {
        let path = entry.expect("failed to read directory entry").path();
        if path.extension().and_then(|value| value.to_str()) == Some("json") {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn case_key_from_truth_file(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .trim_end_matches("_questionnaire_response.json")
        .to_string()
}

fn read_prediction(root: &Path, case_key: &str) -> Option<BTreeMap<String, Value>> {
    let candidates = [
        root.join(format!("{case_key}.json")),
        root.join(format!("{case_key}_prediction.json")),
        root.join(format!("{case_key}_extracted.json")),
    ];
    for path in candidates {
        if path.exists() {
            let value = read_json(&path);
            return Some(flatten_prediction_json(&value));
        }
    }
    None
}

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()))
}

fn flatten_response_answers(response: &Value) -> BTreeMap<String, Value> {
    let mut out = BTreeMap::new();
    if let Some(items) = response.get("item").and_then(Value::as_array) {
        collect_response_answers(items, "", &mut out);
    }
    out
}

fn collect_response_answers(items: &[Value], prefix: &str, out: &mut BTreeMap<String, Value>) {
    for item in items {
        let Some(link_id) = item.get("linkId").and_then(Value::as_str) else {
            continue;
        };
        let path = if prefix.is_empty() {
            link_id.to_string()
        } else {
            format!("{prefix}.{link_id}")
        };
        if let Some(answer) = item
            .get("answer")
            .and_then(Value::as_array)
            .and_then(|answers| answers.first())
        {
            if let Some(value) = answer_value(answer) {
                out.insert(path.clone(), value);
            }
        }
        if let Some(children) = item.get("item").and_then(Value::as_array) {
            collect_response_answers(children, &path, out);
        }
    }
}

fn answer_value(answer: &Value) -> Option<Value> {
    for key in [
        "valueString",
        "valueDate",
        "valueTime",
        "valueInteger",
        "valueDecimal",
        "valueBoolean",
    ] {
        if let Some(value) = answer.get(key) {
            return Some(value.clone());
        }
    }
    None
}

fn flatten_prediction_json(value: &Value) -> BTreeMap<String, Value> {
    if let Some(values) = value.get("values").and_then(Value::as_object) {
        return object_to_map(values);
    }
    if value.get("resourceType").and_then(Value::as_str) == Some("QuestionnaireResponse") {
        return flatten_response_answers(value);
    }
    value.as_object().map(object_to_map).unwrap_or_default()
}

fn object_to_map(object: &Map<String, Value>) -> BTreeMap<String, Value> {
    object
        .iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(key, value)| (key.clone(), normalize_value(value)))
        .collect()
}

fn normalize_value(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(text.trim().to_string()),
        _ => value.clone(),
    }
}

fn values_equal(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (Some(Value::Number(a)), Some(Value::Number(b))) => a.as_f64() == b.as_f64(),
        (Some(Value::String(a)), Some(Value::String(b))) => {
            let left = a.trim();
            let right = b.trim();
            let same_date = match (canonical_date(left), canonical_date(right)) {
                (Some(left_date), Some(right_date)) => left_date == right_date,
                _ => false,
            };
            let same_time = match (canonical_time(left), canonical_time(right)) {
                (Some(left_time), Some(right_time)) => left_time == right_time,
                _ => false,
            };
            left == right || same_date || same_time
        }
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

fn canonical_date(value: &str) -> Option<String> {
    let text = value.trim();
    if text.len() == 10
        && text.as_bytes().get(4) == Some(&b'-')
        && text.as_bytes().get(7) == Some(&b'-')
    {
        let year = &text[0..4];
        let month = &text[5..7];
        let day = &text[8..10];
        if year.chars().all(|ch| ch.is_ascii_digit())
            && month.chars().all(|ch| ch.is_ascii_digit())
            && day.chars().all(|ch| ch.is_ascii_digit())
        {
            return Some(format!("{year}-{month}-{day}"));
        }
    }
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() == 3 && parts[2].len() == 4 {
        let day = format!("{:0>2}", parts[0].trim());
        let month = format!("{:0>2}", parts[1].trim());
        let year = parts[2].trim();
        if year.chars().all(|ch| ch.is_ascii_digit())
            && month.chars().all(|ch| ch.is_ascii_digit())
            && day.chars().all(|ch| ch.is_ascii_digit())
        {
            return Some(format!("{year}-{month}-{day}"));
        }
    }
    None
}

fn canonical_time(value: &str) -> Option<String> {
    let text = value.trim();
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() < 2 {
        return None;
    }
    let hour = format!("{:0>2}", parts[0].trim());
    let minute = format!("{:0>2}", parts[1].trim());
    if hour.chars().all(|ch| ch.is_ascii_digit()) && minute.chars().all(|ch| ch.is_ascii_digit()) {
        Some(format!("{hour}:{minute}"))
    } else {
        None
    }
}

fn ratio(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator as f64 / denominator as f64
    }
}

fn f1(correct: usize, predicted: usize, truth: usize) -> f64 {
    let precision = ratio(correct, predicted);
    let recall = ratio(correct, truth);
    if precision + recall == 0.0 {
        0.0
    } else {
        2.0 * precision * recall / (precision + recall)
    }
}

fn benchmark_markdown(report: &Value) -> String {
    let mut text = String::new();
    text.push_str("# Extraction Benchmark Summary\n\n");
    text.push_str(&format!(
        "- Mode: {}\n",
        report
            .get("prediction_mode")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
    ));
    text.push_str(&format!(
        "- Cases checked: {}\n",
        report
            .get("cases_checked")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Truth fields: {}\n",
        report
            .get("truth_fields")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Predicted fields: {}\n",
        report
            .get("predicted_fields")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Correct fields: {}\n",
        report
            .get("correct_fields")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Precision: {:.3}\n",
        report
            .get("precision")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    ));
    text.push_str(&format!(
        "- Recall: {:.3}\n",
        report.get("recall").and_then(Value::as_f64).unwrap_or(0.0)
    ));
    text.push_str(&format!(
        "- F1: {:.3}\n",
        report.get("f1").and_then(Value::as_f64).unwrap_or(0.0)
    ));
    text.push_str(&format!(
        "- Exact-match cases: {}\n",
        report
            .get("exact_match_cases")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str("\nThis report compares extracted/predicted JSON against the FHIR `QuestionnaireResponse` ground truth. Without a predictions directory, it runs the identity baseline.\n");
    text
}
