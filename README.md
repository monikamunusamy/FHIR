# FHIR-Based Synthetic Clinical Form Generation and Evaluation

This repository contains the implementation work for a master thesis prototype that connects structured FHIR questionnaire data with visually realistic clinical PDF form generation and vision-language-model based extraction evaluation.

The project focuses on Parkinson-related clinical assessment forms. It generates synthetic case data, renders selected clinical form pages as filled PDF packets, stores the same values as FHIR `QuestionnaireResponse` resources, and evaluates whether local vision-language models can read the generated forms back into structured data.

> This repository is a research prototype. The generated data is synthetic and is intended for technical evaluation, benchmarking, and thesis experimentation.

## Research Goal

The main goal is to build a reproducible pipeline that answers the following question:

> Can structured FHIR questionnaire data be used to generate realistic clinical form images, and can local vision-language models extract the values back with measurable accuracy?

The project therefore combines three parts:

1. Synthetic clinical case generation.
2. PDF/image rendering using a FHIR-to-form mapping.
3. Local VLM extraction and comparison against FHIR ground truth.

## Implemented Workflow

```text
Synthetic case data
        |
        v
FHIR QuestionnaireResponse JSON
        |
        +-----------------------------+
        |                             |
        v                             v
Clinical PDF/image rendering      Ground truth for evaluation
        |
        v
Mapped field crops from PDF pages
        |
        v
Ollama / local VLM extraction
        |
        v
Prediction JSON
        |
        v
Benchmark against FHIR QuestionnaireResponse
```

## Key Features

- Rust-based synthetic case generation.
- Five-page clinical form packet rendering.
- FHIR `QuestionnaireResponse` generation for every synthetic case.
- FHIR-to-PDF mapping file with page coordinates and field metadata.
- Browser-based mapping editor for adjusting field positions visually.
- Local VLM extraction through Ollama.
- Field-level prompt configuration for visual extraction.
- Benchmarking of extracted values against FHIR ground truth.
- Validation checks for generated scores, totals, and FHIR response structure.

## Repository Structure

```text
FHIR/
├── src/bin/
│   ├── generate_id_date_batch_rust.rs        # synthetic cases, PDFs, FHIR, QC reports
│   ├── prepare_prae2_templates_rust.rs       # prepares the second Prae-OP template variant
│   ├── run_vlm_extraction_rust.rs            # field crops and local Ollama/VLM extraction
│   ├── benchmark_extraction_rust.rs          # compares predictions against FHIR truth
│   ├── validate_mapping_coverage.rs          # checks mapping/linkId coverage
│   └── validate_questionnaire_response_schema.rs
│
├── mapping/
│   └── pdf_fhir_mapping.json                 # FHIR linkIds, case paths, PDF coordinates
│
├── prompts/
│   ├── vlm_field_prompts.json                # field-specific VLM extraction prompts
│   └── vlm_model_candidates.json
│
├── questionnaires/
│   └── *.json                                # selected FHIR questionnaire definitions
│
├── templates/
│   ├── fog_blank.pdf                         # source form/template material
│   ├── page_previews/                        # primary form page previews
│   ├── page_previews_cleaned/                # cleaned primary form pages
│   └── prae2_page_previews/                  # second Prae-OP form variant pages
│
├── tools/
│   └── mapping_editor/
│       ├── index.html                        # browser-based mapping editor
│       ├── app.js
│       └── styles.css
│
├── docs/
│   └── technical thesis documentation only
│
├── figures/
│   └── selected thesis/README figures only
│
├── Cargo.toml
├── Cargo.lock
└── README.md
```

Generated outputs such as full PDF batches, rendered images, extraction results, benchmark runs, Overleaf drafts, weekly presentation notes, and local meeting materials are intentionally excluded from GitHub. They can be recreated locally by running the commands below.

The clean GitHub repository should contain the reproducible thesis pipeline: Rust source code, mappings, prompts, questionnaire definitions, templates, the mapping editor, selected figures, and technical documentation. It should not contain large generated runs or personal/weekly working notes.

## Main Rust Binaries

### 1. Synthetic Form and FHIR Generation

```text
src/bin/generate_id_date_batch_rust.rs
```

Responsibilities:

- Generate synthetic patient/case-level values.
- Generate clinically plausible score values.
- Render the selected clinical PDF pages.
- Create matching FHIR `QuestionnaireResponse` JSON files.
- Validate totals and generated response structure.

Important functions:

- `generate_cases`
- `render_case_pdf_rust`
- `questionnaire_response`
- `write_fhir_responses`
- `generate_page2_summary`
- `generate_mds_part_iv`
- `generate_fog_scores`
- `validate_generated_run`

### 2. Local VLM Extraction

```text
src/bin/run_vlm_extraction_rust.rs
```

Responsibilities:

- Render generated PDF pages as images.
- Use the mapping file to crop field-level regions.
- Send field crops and prompts to a local Ollama model.
- Normalize the model output.
- Store extracted predictions as JSON.

Important functions:

- `read_mapping_fields`
- `render_needed_pages`
- `crop_for_field`
- `crop_profile`
- `ask_ollama`
- `normalize_answer`
- `write_prompt_plan`

### 3. Extraction Benchmark

```text
src/bin/benchmark_extraction_rust.rs
```

Responsibilities:

- Load FHIR `QuestionnaireResponse` files as ground truth.
- Load VLM prediction JSON files.
- Normalize dates, times, numbers, booleans, and strings.
- Calculate precision, recall, and F1.
- Write benchmark summary and report files.

Important functions:

- `flatten_response_answers`
- `flatten_prediction_json`
- `values_equal`
- `benchmark_markdown`

## FHIR Mapping Layer

```text
mapping/pdf_fhir_mapping.json
```

The mapping file connects the structured FHIR side of the project to the visual PDF side.

Each mapped field contains information such as:

- `page`
- `fieldId`
- `fhirLinkId`
- `sourcePath`
- `generatorKey`
- `x`
- `y`
- `width`
- `valueType`

This allows the generator and the evaluation tools to refer to the same clinical field consistently.

Example meaning:

```text
FHIR linkId -> generated case value -> PDF coordinate -> rendered visual field -> extraction benchmark field
```

## Mapping Editor

The mapping editor is a local browser tool for visually checking and adjusting field coordinates.

Start a local server from the repository root:

```bash
python3 -m http.server 8001
```

Then open:

```text
http://localhost:8001/tools/mapping_editor/
```

The editor shows the clinical page preview and the mapped field boxes. The purpose is to make coordinate correction easier than editing JSON manually.

## Prompt Configuration

```text
prompts/vlm_field_prompts.json
```

This file stores field-specific prompts for local VLM extraction.

The prompts are kept outside the Rust logic so that prompt wording can be tested and improved without changing the extraction program.

Example use:

```text
Read only the handwritten digit inside the Programm box.
Ignore printed labels such as Links, Rechts, Model, STN, VIM, and GPI.
Answer only with the value.
```

## Requirements

Required:

- Rust
- Cargo
- Python 3, only for serving the local mapping editor

Optional for VLM evaluation:

- Ollama
- A local vision-language model, for example `gemma3:4b`, `llava`, or another installed model
- `pdftoppm` / Poppler for rendering PDF pages during extraction

## Installation

Clone the repository:

```bash
git clone https://github.com/monikamunusamy/FHIR.git
cd FHIR
```

Build and test:

```bash
cargo test
```

## Generate Synthetic Clinical Form Packets

Generate the default batch:

```bash
cargo run --bin generate_id_date_batch_rust
```

Generate a specific number of cases:

```bash
FHIR_CASE_COUNT=10 cargo run --bin generate_id_date_batch_rust
```

The output is written to:

```text
rendered_forms/id_date_batch/runs/<run-id>/
```

Typical generated files include:

- filled PDF packets
- FHIR `QuestionnaireResponse` JSON files
- run manifests
- validation summaries

The `rendered_forms/` directory is ignored by Git because generated outputs can become large.

## Run VLM Extraction with Ollama

Start Ollama:

```bash
ollama serve
```

Make sure the model is available, for example:

```bash
ollama pull gemma3:4b
```

Run extraction on a small batch:

```bash
cargo run --bin run_vlm_extraction_rust -- --execute --model gemma3:4b --case-limit 10 --field-limit 15
```

The extraction runner creates:

```text
rendered_forms/id_date_batch/runs/<run-id>/vlm_extraction/model_runs/<model-name>/
```

This folder contains rendered page images, cropped field images, prediction JSON, and prompt-plan metadata.

## Benchmark VLM Output Against FHIR Ground Truth

Run:

```bash
cargo run --bin benchmark_extraction_rust \
  rendered_forms/id_date_batch/runs/<run-id> \
  rendered_forms/id_date_batch/runs/<run-id>/vlm_extraction/model_runs/gemma3_4b/predictions \
  --predicted-only
```

The benchmark compares model predictions against the generated FHIR `QuestionnaireResponse` answers.

Outputs:

```text
extraction_benchmark_report.json
extraction_benchmark_summary.md
```

## Validation

Run all Rust tests:

```bash
cargo test
```

Additional validation tools:

```bash
cargo run --bin validate_mapping_coverage
cargo run --bin validate_questionnaire_response_schema
```

## Current Evaluation Focus

The current implementation focuses on:

- realistic synthetic clinical form rendering,
- alignment of generated handwritten values on clinical form lines,
- preservation of grid/table structure,
- FHIR `QuestionnaireResponse` generation,
- mapping between FHIR fields and PDF fields,
- local VLM extraction through Ollama,
- benchmark comparison against structured FHIR truth.

The most important remaining technical work is improving difficult mixed-format fields such as DBS contact values and scaling the benchmark to larger matched batches.

## Version Control Policy

The repository intentionally tracks:

- Rust source code,
- FHIR questionnaires,
- FHIR-to-PDF mapping configuration,
- prompt configuration,
- form templates and page previews,
- mapping editor source code,
- thesis/project documentation in Markdown.

The repository intentionally ignores:

- generated PDF batches,
- rendered image outputs,
- benchmark run folders,
- temporary meeting files,
- local downloaded handwriting experiments,
- Rust build artifacts.

This keeps the GitHub repository reproducible, reviewable, and lightweight.

## Thesis Context

This work is part of a master thesis exploring how FHIR-based structured questionnaire data can be connected with realistic clinical form generation and evaluated using local visual-language models.

The implementation is designed to support technical discussion around:

- FHIR `QuestionnaireResponse` as structured ground truth,
- mapping between structured resources and visual documents,
- synthetic clinical document generation,
- visual realism and handwriting-style rendering,
- prompt-based local VLM extraction,
- extraction accuracy benchmarking.
