# Current Thesis Implementation Status

## Completed Pipeline

The current implementation is a Rust-based synthetic clinical form pipeline for the selected five-page Parkinson assessment packet.

Implemented components:

- Rust synthetic case generator.
- Rust PDF renderer for the selected five clinical pages.
- Rust FHIR `QuestionnaireResponse` generator.
- Rust quality-control validation.
- Rust FHIR questionnaire-schema validation.
- Rust mapping coverage validation.
- Rust extraction benchmark scaffold.
- Rust Ollama / visual-language extraction runner.
- Local browser mapping editor.
- JSON mapping file between FHIR fields, generated case values, and PDF coordinates.

## Current Run Command

Generate 10 synthetic cases:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
cargo run --bin generate_id_date_batch_rust
```

Generate with a named run:

```bash
FHIR_RUN_ID=thesis-final-10 cargo run --bin generate_id_date_batch_rust
```

The latest run pointer is written to:

```text
rendered_forms/id_date_batch/latest_run.json
```

## Validation Commands

Validate generated FHIR responses against the questionnaire schema:

```bash
cargo run --bin validate_questionnaire_response_schema
```

Validate mapping coverage:

```bash
cargo run --bin validate_mapping_coverage
```

Run the extraction benchmark identity baseline:

```bash
cargo run --bin benchmark_extraction_rust
```

Create the visual-language/Ollama extraction plan:

```bash
cargo run --bin run_vlm_extraction_rust -- --dry-run
```

Run extraction with a local Ollama visual model:

```bash
cargo run --bin run_vlm_extraction_rust -- --execute --model llava
```

Run the benchmark against external model predictions:

```bash
cargo run --bin benchmark_extraction_rust rendered_forms/id_date_batch/runs/<run-id> outputs/model_predictions
```

## FHIR Mechanism

FHIR is used as the structured ground-truth layer.

The `Questionnaire` defines the expected clinical fields:

```text
page-1.patient-id
page-2.dbs-system
page-4.part-iv-total
page-5.fog-total-a
```

The Rust generator creates one synthetic case record. The same generated values are written into:

- the PDF form as visible handwritten or marked values,
- the FHIR `QuestionnaireResponse` as structured JSON,
- the manifest and validation reports.

This makes the FHIR response the answer key for evaluation.

## Mapping Mechanism

The mapping file connects three layers:

```text
FHIR linkId -> generated case source path -> PDF coordinate
```

Example:

```json
{
  "id": "page1.patient-id",
  "fhirLinkId": "page-1.patient-id",
  "sourcePath": "case_id",
  "pdfKey": "HEADER_FIELDS[0].id",
  "x": 430,
  "y": 55,
  "width": 105
}
```

The mapping editor displays these fields on top of the form preview so coordinates can be checked visually.

## Evaluation Mechanism

The next research step is to test extraction models:

1. Render the generated PDFs/pages as images.
2. Send page images to OCR, a visual-language model, or a local Ollama workflow.
3. Ask the model to return JSON using known FHIR-style field paths.
4. Compare the model JSON against the FHIR `QuestionnaireResponse` truth.
5. Report precision, recall, F1, exact-match cases, and field-level errors.

The Rust benchmark can already compare predicted JSON against FHIR truth. If no prediction folder is provided, it runs an identity baseline where FHIR truth is compared with itself.

The Ollama/VLM runner adapts Chris's previous notebook approach. It asks field-level visual questions on generated PDF page images and writes prediction JSON that can be benchmarked against FHIR ground truth.

## Completed Quality Checks

The pipeline validates:

- unique case IDs,
- PDF files exist,
- FHIR files exist,
- FHIR subject ID matches the case ID,
- FOG totals match item scores,
- MDS-UPDRS totals match item scores,
- MDS-UPDRS Part IV total matches item scores,
- FHIR answer paths are valid against the questionnaire schema,
- mapping fields have valid coordinates and traceable FHIR paths.

Latest checked run:

```text
rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01
```

Latest verification result:

```text
cargo check --bins                         PASS
validate_questionnaire_response_schema     PASS
validate_mapping_coverage                  PASS
benchmark_extraction_rust identity mode    PASS, F1 = 1.000
run_vlm_extraction_rust dry-run plan       PASS
```

## Still Future Work

The remaining work is mostly experimental and thesis-writing work, not core generator construction:

- Run real model/Ollama extraction experiments on generated page images.
- Collect prediction JSON from at least one model.
- Use the Rust benchmark to compare predictions against FHIR truth.
- Add screenshots and result tables to the thesis.
- Improve handwriting further if human evaluators still find it too regular.
- Decide whether to scale from 10 visually checked cases to 100 final cases.

## Thesis Claim Supported By The Current Code

The current implementation supports this thesis claim:

```text
A Rust pipeline can generate clinically plausible synthetic Parkinson assessment forms, produce matching FHIR QuestionnaireResponse ground truth, map FHIR fields to PDF coordinates, and validate consistency for downstream extraction-model evaluation.
```
