# Thesis Project Structure With Implemented Work

## 1. Thesis Direction From The Provided PDF

The thesis material describes the project as:

```text
Digitalizing forms to HL7 FHIR
```

The main idea is to connect paper-based clinical forms with structured FHIR data.

The workflow shown in the thesis PDF is:

```text
FHIR Questionnaire
        |
        v
Generate artificial QuestionnaireResponse
        |
        v
Simulate the response on paper
        |
        v
Extract response from scan
        |
        v
Compare extracted response against FHIR ground truth
```

The proposed work is divided into these parts:

1. Select 3 to 5 questionnaire/form types.
2. Create FHIR resources for the selected forms.
3. Generate artificial responses.
4. Simulate the responses visually on paper.
5. Implement handwriting, checkmarks, corrections, and distortions.
6. Use the generated FHIR response as the label/ground truth.
7. Benchmark extraction methods later.

Our current project follows this structure.

## 2. Current Project Goal

The implemented project generates synthetic Parkinson clinical assessment forms and matching FHIR `QuestionnaireResponse` files.

The generated PDF is the visual paper version.

The generated FHIR `QuestionnaireResponse` is the structured label/ground truth.

The mapping file connects the structured FHIR fields to their visual positions on the PDF.

```text
synthetic clinical case
        |
        +--> realistic PDF form
        |
        +--> FHIR QuestionnaireResponse
        |
        +--> validation reports
        |
        +--> extraction benchmark input
```

## 3. Selected Forms In The Current Work

We selected a five-page Parkinson assessment packet:

```text
Page 1 - Patient, date, medication, and contents checklist
Page 2 - Stimulation parameters and clinical summary scores
Page 3 - MDS-UPDRS assessment sheet
Page 4 - MDS-UPDRS Part IV
Page 5 - Freezing of Gait score
```

This satisfies the thesis requirement to select a small group of clinical forms for the first implementation.

## 4. Full Project Structure

```text
FHIR/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs
│   └── bin/
│       ├── generate_id_date_batch_rust.rs
│       ├── validate_questionnaire_response_schema.rs
│       ├── validate_mapping_coverage.rs
│       ├── benchmark_extraction_rust.rs
│       └── clean_page_templates_rust.rs
├── questionnaires/
│   ├── clinical_packet_questionnaire.json
│   ├── fog_questionnaire.json
│   ├── mds_updrs_questionnaire.json
│   └── selected_forms_mapping.json
├── mapping/
│   └── pdf_fhir_mapping.json
├── templates/
├── assets/
│   ├── handwriting/
│   ├── o_marks/
│   └── x_marks/
├── rendered_forms/
│   ├── id_date_batch/
│   ├── mds_reference_previews/
│   ├── original_reference_previews/
│   └── blank_form_previews/
├── tools/
│   └── mapping_editor/
│       ├── index.html
│       ├── app.js
│       └── styles.css
├── docs/
├── outputs/
├── dataset/
├── dataset_mds/
├── dataset_profiles/
└── prompts/
```

## 5. Folder Explanation And Our Implemented Work

### `src/bin/generate_id_date_batch_rust.rs`

This is the main Rust generator.

It performs the core thesis work:

- creates synthetic patient/case data,
- generates valid IDs and dates,
- generates medication values,
- generates stimulation parameters,
- generates clinical score values,
- calculates totals automatically,
- renders values onto clinical PDF templates,
- creates one FHIR `QuestionnaireResponse` per case,
- writes output manifests and validation reports.

This file is responsible for the main data flow:

```text
case data -> PDF output
case data -> FHIR QuestionnaireResponse
case data -> validation report
```

### `questionnaires/clinical_packet_questionnaire.json`

This file is the FHIR `Questionnaire` schema for the selected five-page clinical packet.

It defines the expected clinical fields, for example:

```text
page-1.patient-id
page-1.exam-date
page-2.dbs-system
page-2.program-number
page-3.mds-updrs-part-iii.3.1.3.1-a
page-4.part-iv-total
page-5.fog-total-a
```

In FHIR terms:

- `Questionnaire` = the empty clinical form/schema.
- `QuestionnaireResponse` = one filled synthetic patient case.

Recent update:

- added missing page 2 `prae-op` schema field,
- added missing page 3 MDS-UPDRS checkbox schema fields,
- made generated responses consistent with the schema.

### `mapping/pdf_fhir_mapping.json`

This file connects FHIR data to visual PDF placement.

Each field contains:

```text
field id
FHIR linkId
source path in generated case data
PDF renderer key
field type
PDF x/y coordinate
width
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

Why this is important:

```text
FHIR knows what the value means.
The case data knows what value to generate.
The PDF coordinate knows where to draw it.
```

This mapping is the bridge between structured medical data and the visual clinical form.

### `tools/mapping_editor/`

This is the browser-based visual mapping editor.

It shows:

- the clinical PDF page preview,
- blue mapping boxes,
- selected field metadata,
- FHIR `linkId`,
- source path,
- PDF renderer key,
- x/y coordinates.

Purpose:

- visually check whether mapped boxes are placed correctly,
- adjust field positions,
- explain the mapping format to supervisors.

Run command:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
python3 -m http.server 8001
```

Open:

```text
http://localhost:8001/tools/mapping_editor/
```

### `src/bin/validate_questionnaire_response_schema.rs`

This Rust validator checks whether generated FHIR `QuestionnaireResponse` files match the questionnaire schema.

It answers:

```text
Are all generated FHIR response fields known by the Questionnaire?
Are there unknown response paths?
```

Latest result:

```text
PASS
Unknown response paths: 0
```

### `src/bin/validate_mapping_coverage.rs`

This Rust validator checks whether the mapping file is technically correct.

It validates:

- FHIR paths in the mapping exist in the Questionnaire,
- generated response paths are covered by the mapping,
- mapping coordinates are valid,
- there are no unknown mapped fields.

Latest result:

```text
PASS
Unknown mapped paths: 0
Response paths not mapped: 0
Coordinate errors: 0
```

### `src/bin/benchmark_extraction_rust.rs`

This Rust benchmark is prepared for the next thesis step.

It compares:

```text
model extracted JSON
        vs
FHIR QuestionnaireResponse ground truth
```

Metrics:

```text
precision
recall
F1 score
exact-match cases
field-level errors
```

Current identity baseline:

```text
PASS
F1 = 1.000
```

This means the benchmark logic works when FHIR truth is compared with itself. The next step is to test real OCR or visual-language model predictions.

### `templates/`

This folder stores blank PDF/page templates.

The renderer uses these as the clinical form background.

Our work:

- selected the relevant pages,
- cleaned/used templates where needed,
- preserved the grid/table layout,
- placed generated handwriting/checkmarks on top.

### `assets/`

This folder stores rendering assets.

Important subfolders:

```text
assets/handwriting/
assets/o_marks/
assets/x_marks/
```

Our work:

- experimented with handwriting styles,
- adjusted ink color and transparency,
- improved tick/check mark style,
- improved O/X placement and visual realism.

### `rendered_forms/id_date_batch/`

This is the main output area.

It contains generated runs.

Each run contains:

```text
PDF files
FHIR QuestionnaireResponse files
manifest JSON/CSV
quality-control report
schema validation report
mapping coverage report
extraction benchmark report
preview images
```

Latest checked run:

```text
rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01
```

### `docs/`

This folder contains explanation and thesis support material.

Important files:

```text
docs/current_thesis_status.md
docs/project_structure_and_modifications.md
docs/thesis_project_structure_with_work.md
docs/thesis_structure.md
docs/fhir_mapping_editor_concept.md
docs/extraction_benchmark.md
docs/handwriting_synthesis.md
docs/visual_model_evaluation_plan.md
```

## 6. Implemented Pipeline

The current implemented pipeline is:

```text
1. Define the FHIR Questionnaire schema
2. Generate synthetic clinical case values in Rust
3. Render values onto selected clinical PDF pages
4. Generate matching FHIR QuestionnaireResponse JSON
5. Save PDF, FHIR JSON, and manifest outputs
6. Validate FHIR response against Questionnaire schema
7. Validate FHIR-to-PDF mapping coverage
8. Prepare benchmark for extraction evaluation
```

## 7. FHIR Role In The Project

FHIR is not used only as a storage format. It is the ground-truth layer of the whole project.

In this project:

```text
Questionnaire = defines the clinical fields
QuestionnaireResponse = contains the generated answer values
Mapping JSON = connects FHIR fields to PDF positions
Benchmark = compares extracted values against FHIR ground truth
```

This makes the generated PDFs useful for evaluation, because every visible value on the PDF has a corresponding structured value in FHIR.

## 8. Mapping Role In The Project

The mapping is needed because FHIR knows the clinical meaning, but not the visual location on the PDF.

For example:

```text
FHIR field:
page-1.patient-id

Generated value:
785845

PDF location:
page 1, x = 430, y = 55
```

The mapping connects all three.

Without mapping, it is difficult to explain how a structured FHIR field becomes a handwritten value on a clinical form.

## 9. Recent Modifications

The latest modifications were technical consistency improvements.

Completed:

- Added missing schema fields for page 2 and page 3.
- Fixed FHIR response/schema mismatch.
- Fixed mapping/schema mismatch.
- Added Rust mapping coverage validation.
- Added Rust extraction benchmark scaffold.
- Updated thesis documentation.
- Verified the latest run.

Latest verification:

```text
cargo check --bins                         PASS
validate_questionnaire_response_schema     PASS
validate_mapping_coverage                  PASS
benchmark_extraction_rust identity mode    PASS, F1 = 1.000
```

## 10. Current Completed Work Compared To Thesis PDF

| Thesis PDF Requirement | Current Status |
|---|---|
| Select 3 to 5 questionnaires/forms | Completed: selected 5-page Parkinson packet |
| Create FHIR resources | Completed: clinical FHIR Questionnaire and QuestionnaireResponse |
| Generate artificial responses | Completed in Rust |
| Simulate response on paper | Completed with PDF rendering |
| Artificial handwriting/checkmarks | Implemented and iteratively improved |
| Paper/form visual realism | Implemented with scanned/blank templates and placement tuning |
| Mapping between FHIR and output | Completed with JSON mapping and visual editor |
| Local execution | Completed with Rust/local browser workflow |
| Benchmark extraction | Scaffold completed; real model predictions still pending |
| Compare pipeline performance | Pending future experiment |

## 11. Still Pending Work

The core generator is implemented. The remaining work is mainly evaluation and thesis writing.

Pending:

- visually approve the final 10 generated cases,
- scale from 10 cases to 100 cases,
- run OCR / visual-language / Ollama extraction,
- collect extracted JSON predictions,
- compare predictions against FHIR `QuestionnaireResponse`,
- report precision, recall, F1, exact-match cases, and field-level errors,
- add screenshots and result tables to the thesis,
- continue improving handwriting/checkmark realism if required.

## 12. Short Modification Note

Recently, the FHIR schema and mapping validation were improved. The generated FHIR responses already contained page 2 and page 3 fields, but some of these fields were not yet formally defined in the `Questionnaire` schema. These missing schema definitions were added. After this update, both schema validation and mapping coverage validation pass. This makes the pipeline technically consistent: the PDF, generated case data, FHIR `QuestionnaireResponse`, and mapping file now refer to the same clinical fields.

## 13. Short Explanation For Chris

The implementation now follows the direction from the thesis proposal. I selected five clinical form pages, created the FHIR schema for them, generated artificial responses in Rust, rendered those responses onto realistic PDF forms, and generated matching FHIR `QuestionnaireResponse` files. I also created a mapping format between FHIR fields and PDF coordinates, together with a visual browser editor. The latest technical update fixed the schema and mapping consistency, and the current validators pass. The remaining work is to run extraction experiments and compare model output against the FHIR ground truth.
