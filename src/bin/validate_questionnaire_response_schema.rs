use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const QUESTIONNAIRE_PATH: &str = "questionnaires/clinical_packet_questionnaire.json";
const LATEST_RUN_PATH: &str = "rendered_forms/id_date_batch/latest_run.json";

fn main() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = env::args().collect();
    let run_dir = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        latest_run_dir(&repo)
    };

    let questionnaire_path = repo.join(QUESTIONNAIRE_PATH);
    let questionnaire: Value = read_json(&questionnaire_path);
    let schema_paths = questionnaire_answer_paths(&questionnaire);
    let response_dir = repo.join(&run_dir).join("fhir_responses");

    let mut case_reports = Vec::new();
    let mut total_missing = BTreeSet::new();
    let mut total_unknown = BTreeSet::new();
    let mut checked_cases = 0_usize;

    for entry in fs::read_dir(&response_dir).expect("failed to read fhir_responses directory") {
        let path = entry.expect("failed to read directory entry").path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        checked_cases += 1;
        let response: Value = read_json(&path);
        let response_paths = response_answer_paths(&response);
        let unknown: BTreeSet<_> = response_paths.difference(&schema_paths).cloned().collect();
        let missing: BTreeSet<_> = schema_paths.difference(&response_paths).cloned().collect();
        total_unknown.extend(unknown.iter().cloned());
        total_missing.extend(missing.iter().cloned());

        case_reports.push(json!({
            "file": path.file_name().and_then(|name| name.to_str()).unwrap_or_default(),
            "response_answer_count": response_paths.len(),
            "unknown_answer_paths": unknown,
            "missing_schema_paths": missing,
        }));
    }

    let passed = total_unknown.is_empty();
    let report = json!({
        "questionnaire": questionnaire_path,
        "run_dir": run_dir,
        "checked_cases": checked_cases,
        "schema_answer_path_count": schema_paths.len(),
        "result": if passed { "PASS" } else { "FAIL" },
        "unknown_answer_paths": total_unknown,
        "missing_schema_paths_union": total_missing,
        "case_reports": case_reports,
    });

    let report_path = repo
        .join(&run_dir)
        .join("questionnaire_schema_validation.json");
    fs::write(
        &report_path,
        serde_json::to_string_pretty(&report).expect("failed to serialize report"),
    )
    .expect("failed to write schema validation report");

    let summary_path = repo
        .join(&run_dir)
        .join("questionnaire_schema_validation.md");
    fs::write(&summary_path, schema_summary_markdown(&report))
        .expect("failed to write schema validation summary");

    println!(
        "Questionnaire schema validation: {}",
        if passed { "PASS" } else { "FAIL" }
    );
    println!("Report: {}", report_path.display());
    println!("Summary: {}", summary_path.display());
}

fn latest_run_dir(repo: &Path) -> PathBuf {
    let latest: Value = read_json(&repo.join(LATEST_RUN_PATH));
    latest
        .get("run_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .expect("latest_run.json does not contain run_dir")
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

fn schema_summary_markdown(report: &Value) -> String {
    let mut text = String::new();
    text.push_str("# Questionnaire Schema Validation\n\n");
    text.push_str(&format!(
        "- Result: {}\n",
        report
            .get("result")
            .and_then(Value::as_str)
            .unwrap_or("UNKNOWN")
    ));
    text.push_str(&format!(
        "- Cases checked: {}\n",
        report
            .get("checked_cases")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Schema answer paths: {}\n",
        report
            .get("schema_answer_path_count")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    text.push_str(&format!(
        "- Unknown response paths: {}\n",
        report
            .get("unknown_answer_paths")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    ));
    text.push_str(&format!(
        "- Missing schema paths union: {}\n",
        report
            .get("missing_schema_paths_union")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    ));

    if let Some(unknown) = report.get("unknown_answer_paths").and_then(Value::as_array) {
        if !unknown.is_empty() {
            text.push_str("\n## Unknown Response Paths\n\n");
            for path in unknown.iter().filter_map(Value::as_str) {
                text.push_str(&format!("- `{path}`\n"));
            }
        }
    }
    text
}
