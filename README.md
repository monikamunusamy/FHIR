# FHIR Clinical Form Generator

Rust-based thesis prototype for generating synthetic Parkinson clinical form packets, matching FHIR `QuestionnaireResponse` files, a FHIR-to-PDF mapping layer, and local VLM/Ollama extraction benchmarks.

## Main Components

- `src/bin/generate_id_date_batch_rust.rs`  
  Generates synthetic cases, renders five-page PDF packets, writes FHIR `QuestionnaireResponse` JSON, and validates totals.

- `mapping/pdf_fhir_mapping.json`  
  Connects FHIR `linkId` values to generated case fields and PDF coordinates.

- `tools/mapping_editor/`  
  Local browser editor for visually checking and adjusting mapping coordinates.

- `prompts/vlm_field_prompts.json`  
  Field-level prompts used by the VLM extraction runner.

- `src/bin/run_vlm_extraction_rust.rs`  
  Renders PDF pages to images, crops mapped fields, sends crops to a local Ollama vision model, and writes prediction JSON.

- `src/bin/benchmark_extraction_rust.rs`  
  Compares model predictions against generated FHIR `QuestionnaireResponse` ground truth.

## Generate Synthetic Clinical Packets

```bash
cargo run --bin generate_id_date_batch_rust
```

Optional case count:

```bash
FHIR_CASE_COUNT=10 cargo run --bin generate_id_date_batch_rust
```

Generated PDFs and benchmark outputs are written under `rendered_forms/`, which is intentionally ignored by Git because it can become large.

## Open Mapping Editor

```bash
python3 -m http.server 8001
```

Then open:

```text
http://localhost:8001/tools/mapping_editor/
```

## Run Local VLM Extraction

Start Ollama separately, then run:

```bash
cargo run --bin run_vlm_extraction_rust -- --execute --model gemma3:4b --case-limit 10 --field-limit 15
```

## Benchmark Extraction Against FHIR Ground Truth

```bash
cargo run --bin benchmark_extraction_rust rendered_forms/id_date_batch/runs/<run-folder> rendered_forms/id_date_batch/runs/<run-folder>/vlm_extraction/model_runs/gemma3_4b/predictions --predicted-only
```

## Repository Policy

The repository keeps source code, mappings, prompts, questionnaires, templates, and documentation. Generated PDFs, rendered images, benchmark runs, local meeting outputs, and Rust build artifacts are ignored to keep GitHub clean.
