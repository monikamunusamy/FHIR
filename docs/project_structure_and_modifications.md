# Project Structure And Recent Modifications

## Project Purpose

This project generates synthetic Parkinson clinical assessment forms and matching FHIR `QuestionnaireResponse` ground truth. The goal is to create realistic-looking clinical PDFs and a structured data layer that can later be used to evaluate OCR, visual-language models, or local Ollama extraction workflows.

The main workflow is now centered around Rust:

```text
synthetic case data -> PDF clinical form -> FHIR QuestionnaireResponse -> validation -> extraction benchmark
```

## Main Project Structure

```text
FHIR/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs
│   └── bin/
├── questionnaires/
├── mapping/
├── templates/
├── assets/
├── rendered_forms/
├── tools/
├── docs/
├── outputs/
├── dataset/
├── dataset_mds/
├── dataset_profiles/
└── prompts/
```

## Important Files And Folders

### `Cargo.toml` and `Cargo.lock`

These files define the Rust project and its dependencies. The main generation, validation, mapping checks, and benchmark tools are executed with `cargo run --bin ...`.

### `src/main.rs`

This is the Rust project entry point. The main implemented thesis workflow is mostly inside separate binaries under `src/bin/`.

### `src/bin/`

This folder contains the executable Rust tools.

Important binaries:

```text
generate_id_date_batch_rust.rs
```

Generates synthetic clinical cases, renders the selected PDF pages, creates FHIR `QuestionnaireResponse` JSON files, and writes manifests and validation outputs.

```text
validate_questionnaire_response_schema.rs
```

Checks whether the generated FHIR `QuestionnaireResponse` fields match the official project `Questionnaire` schema.

```text
validate_mapping_coverage.rs
```

Checks whether the visual mapping file uses valid FHIR `linkId` paths, valid PDF coordinates, and whether generated response fields are covered by the mapping.

```text
benchmark_extraction_rust.rs
```

Compares extracted or predicted JSON against the FHIR `QuestionnaireResponse` ground truth. Without external predictions, it runs an identity baseline.

### `questionnaires/`

This folder contains FHIR questionnaire definitions.

Important file:

```text
questionnaires/clinical_packet_questionnaire.json
```

This defines the expected clinical fields for the selected 5-page packet. It contains page-level groups such as:

```text
page-1
page-2
page-3
page-4
page-5
```

Each generated `QuestionnaireResponse` must follow this structure.

### `mapping/`

This folder contains the mapping between FHIR fields, generated case data, and PDF placement.

Important file:

```text
mapping/pdf_fhir_mapping.json
```

Each mapping entry connects:

```text
FHIR linkId -> generated case source path -> PDF renderer key -> PDF coordinates
```

Example:

```json
{
  "id": "page1.patient-id",
  "fhirLinkId": "page-1.patient-id",
  "sourcePath": "case_id",
  "pdfKey": "HEADER_FIELDS[0].id",
  "type": "string",
  "x": 430,
  "y": 55,
  "width": 105
}
```

This mapping is important because it explains how a structured FHIR value is connected to a visual position on the clinical form.

### `templates/`

This folder contains the blank clinical form templates and page previews used as the visual base for rendering.

The generator writes values onto these templates instead of creating the form layout from scratch.

### `assets/`

This folder contains visual assets used during rendering.

Examples:

```text
assets/handwriting/
assets/o_marks/
assets/x_marks/
```

These assets support handwritten-looking text, O marks, X marks, and tick/check marks.

### `rendered_forms/`

This is the main output folder.

Important path:

```text
rendered_forms/id_date_batch/
```

Generated runs are stored here.

Latest run pointer:

```text
rendered_forms/id_date_batch/latest_run.json
```

Example run folder:

```text
rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/
```

Each run folder contains:

```text
generated PDFs
FHIR QuestionnaireResponse JSON files
manifest files
quality-control reports
mapping validation reports
schema validation reports
benchmark reports
preview images
```

### `tools/mapping_editor/`

This folder contains the local browser mapping editor.

Important files:

```text
tools/mapping_editor/index.html
tools/mapping_editor/app.js
tools/mapping_editor/styles.css
```

The editor displays the PDF page preview and overlays draggable mapping boxes. It is used to inspect and adjust the coordinate positions of mapped fields.

Run it with:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
cargo run --bin serve_mapping_editor_rust -- --port 8001
```

Then open:

```text
http://localhost:8001/tools/mapping_editor/
```

### `docs/`

This folder contains thesis notes, implementation explanations, and progress documentation.

Important current files:

```text
docs/current_thesis_status.md
docs/project_structure_and_modifications.md
```

### `outputs/`

This folder contains shareable notes, screenshots, and examples prepared for supervisor communication.

### `dataset/`, `dataset_mds/`, and `dataset_profiles/`

These folders contain generated or prepared synthetic data profiles used by the generator. They support case-level variation across patients, timepoints, and clinical score patterns.

### `prompts/`

This folder is used for prompt-related material for possible extraction or model evaluation work.

## Current Run Commands

Generate 10 synthetic cases:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
cargo run --bin generate_id_date_batch_rust
```

Generate with a named run:

```bash
FHIR_RUN_ID=thesis-final-10 cargo run --bin generate_id_date_batch_rust
```

Validate FHIR schema:

```bash
cargo run --bin validate_questionnaire_response_schema
```

Validate mapping:

```bash
cargo run --bin validate_mapping_coverage
```

Run extraction benchmark identity baseline:

```bash
cargo run --bin benchmark_extraction_rust
```

Run extraction benchmark against model predictions:

```bash
cargo run --bin benchmark_extraction_rust rendered_forms/id_date_batch/runs/<run-id> outputs/model_predictions
```

## Recent Modifications

The latest technical modification was focused on making the FHIR schema, generated FHIR responses, and mapping file consistent.

Changes made:

- Added the missing `page-2.prae-op` field to the FHIR questionnaire schema.
- Added the missing page 3 MDS-UPDRS checkbox fields to the FHIR questionnaire schema.
- Confirmed that generated `QuestionnaireResponse` files no longer contain unknown response paths.
- Confirmed that the mapping file no longer contains unknown FHIR paths.
- Confirmed that all mapped fields have valid PDF coordinates.
- Added a Rust mapping coverage validator.
- Added a Rust extraction benchmark scaffold.
- Updated the thesis status documentation.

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
```

## Current Thesis Status

The core technical pipeline is now implemented:

- Synthetic clinical case generation.
- Realistic PDF form rendering.
- FHIR `QuestionnaireResponse` generation.
- FHIR schema validation.
- FHIR-to-PDF mapping.
- Mapping editor.
- Mapping coverage validation.
- Extraction benchmark scaffold.

The remaining thesis work is mainly experimental:

- Run real OCR / visual-language / Ollama extraction on generated PDFs.
- Collect extracted JSON predictions.
- Compare predictions against FHIR ground truth.
- Report precision, recall, F1, exact-match cases, and field-level errors.
- Add screenshots and result tables to the thesis.
- Scale from 10 visually checked cases to 100 final cases after visual approval.

## Short Note For Supervisor

The project now has a validated Rust-based generation pipeline. The generated PDF values and the FHIR `QuestionnaireResponse` values come from the same synthetic case data, so the FHIR response can be used as ground truth. A separate mapping JSON connects FHIR `linkId` fields to source data paths and PDF coordinates. The mapping editor allows visual inspection of these coordinates. The latest validation confirms that the FHIR schema, generated responses, and mapping file are consistent.
