# Synthetic Clinical Forms with HL7 FHIR Ground Truth

A master's thesis project that connects synthetic Parkinson-related assessment forms, structured FHIR answers, and local vision-language-model evaluation. The core workflow is implemented in Rust. The browser mapping editor uses HTML and JavaScript and is served by a Rust binary.

## Final thesis

- [Compiled thesis](thesis/main.pdf)
- [LaTeX source](thesis/main.tex)
- [Thesis build instructions](thesis/README.md)

The thesis documents a primary dataset of **100 synthetic cases, 500 PDF pages, and 100 QuestionnaireResponses**, plus a second Prae-OP template layout. Generated data is for research and technical evaluation; clinical validity is not established.

## Workflow

1. Define questions, groups, `linkId`s, and answer types in FHIR Questionnaires.
2. Generate case values and a case-level handwriting profile.
3. Render the form packet and write the corresponding QuestionnaireResponse.
4. Use mapping metadata to identify answer regions and prepare field crops.
5. Run local VLM extraction through Ollama.
6. Compare normalised predictions against structured answers and inspect field-level errors.

The generator currently uses page-specific Rust placement code; extraction and the mapping editor read the mapping JSON. Coordinate changes must be kept consistent between them.

## Recorded results

These are historical experiments described in the thesis, not scores for every generated page or for the latest rendering revision.

| Experiment | Evaluated cases | Reference fields | Predictions | Correct | F1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Gemma five-field baseline | 10 | 50 | 50 | 46 | 0.920 |
| Gemma expanded selection | 3 | 44 | 45 | 27 | 0.607 |
| Earlier-style pilot | 3 | 15 | 15 | 15 | 1.000 |
| Later-style pilot | 3 | 15 | 15 | 15 | 1.000 |

The baseline recovered four of five field types correctly in all ten cases; its four errors concerned the operation date. Expanded-test incorrect values were on page 2, with one extra Mattis prediction. The saved mapping check covered all 267 answer paths in one sample response, while two Questionnaire paths remained unmapped.

**Scoring scope:** `--predicted-only` restricts reference answers to predicted paths. Its recall therefore does not measure complete-form recovery. Some historical reports count empty cases as exact matches; the table excludes those cases. Omitting the predictions directory runs a truth-against-itself identity check, not a VLM experiment. The generator's PASS status covers its programmed checks, not visual quality or complete FHIR conformance.

## Requirements

- Rust/Cargo supporting edition 2024; run commands from this repository root.
- The template images included in `templates/`.
- For extraction: Poppler's `pdftoppm`, a running local Ollama service, and an installed vision model.
- For thesis compilation only: Tectonic, or a LaTeX installation with pdfLaTeX.

No Python is required for the generation, extraction, benchmarking, or mapping-editor commands below.

**Fonts:** exact handwriting depends on local fonts. The generator searches `assets/handwriting/writer_01/style.ttf`, `writer_02/style.ttf`, local Caveat/Camiro paths, and macOS fonts before falling back to Helvetica Oblique. Local font assets are not distributed here. Inspect `handwriting_font_candidates` before reproducing the visual style on another machine; configure equivalent locally licensed fonts. A fresh checkout can render with the fallback, but will not reproduce the thesis handwriting exactly.

## Build and test

```sh
cargo build --locked
cargo test --locked
```

## Generate forms and FHIR responses

Choose a new run ID each time; existing run directories are not overwritten.

```sh
FHIR_CASE_COUNT=100 FHIR_RUN_ID=primary-100 cargo run --locked --bin generate_id_date_batch_rust
```

Outputs appear under `rendered_forms/id_date_batch/runs/primary-100/`: PDFs, FHIR responses, manifests, rendering audit, and validation/quality-control reports. Generation updates `rendered_forms/id_date_batch/latest_run.json`.

To generate the second template family:

```sh
FHIR_TEMPLATE_SET=prae2 FHIR_CASE_COUNT=10 FHIR_RUN_ID=prae2-10 cargo run --locked --bin generate_id_date_batch_rust
```

The latest six-case rendering revision raises examination dates above the rule and assigns distinct handwriting fonts to cases 2, 4, and 6. It is separate from the historical extraction results above. Reproduction depends on the source version, seed, fonts, templates, and configuration together.

## Inspect mappings

```sh
cargo run --locked --bin serve_mapping_editor_rust -- --port 8001
```

Open [the local mapping editor](http://localhost:8001/tools/mapping_editor/). Run from the repository root so its relative assets resolve.

```sh
cargo run --locked --bin validate_mapping_coverage
cargo run --locked --bin validate_questionnaire_response_schema -- rendered_forms/id_date_batch/runs/primary-100
```

Inspect the emitted reports, including unmapped Questionnaire paths and the sample-response scope of mapping validation. These are project-specific checks.

## Local extraction and benchmarking

Start Ollama and install a vision model:

```sh
ollama serve
```

In another terminal:

```sh
ollama pull gemma3:4b
cargo run --locked --bin run_vlm_extraction_rust -- \
  --run-dir rendered_forms/id_date_batch/runs/primary-100 \
  --model gemma3:4b --case-limit 10 --field-limit 5
```

This creates a plan without calling the model. Add `--execute` to run extraction. Executing again for the same run/model replaces that model output's generated images, crops, and predictions; preserve prior experiments before rerunning.

```sh
cargo run --locked --bin run_vlm_extraction_rust -- \
  --run-dir rendered_forms/id_date_batch/runs/primary-100 \
  --execute --model gemma3:4b --case-limit 10 --field-limit 5

cargo run --locked --bin benchmark_extraction_rust -- \
  rendered_forms/id_date_batch/runs/primary-100 \
  rendered_forms/id_date_batch/runs/primary-100/vlm_extraction/model_runs/gemma3_4b/predictions \
  --predicted-only
```

Keep model, case selection, prompts, crops, and normalisation matched when comparing experiments. Field limits select the first entries in `prompts/vlm_field_prompts.json`.

## Repository layout

| Path | Purpose |
| --- | --- |
| `src/bin/` | Rust generation, rendering, extraction, validation, benchmarking, and local server |
| `questionnaires/` | FHIR question definitions |
| `mapping/` | Field identities and PDF coordinates |
| `prompts/` | Field prompts and model configuration |
| `templates/` | Primary and Prae-OP form backgrounds |
| `tools/mapping_editor/` | Browser editor source |
| `docs/` | Technical documentation and historical development notes |
| `figures/` | Project illustrations |
| `thesis/` | Final thesis PDF, LaTeX source, and referenced figure assets |

Generated runs, local fonts, meeting materials, previews, and build caches are excluded from Git. Historical experiment outputs are retained locally because they support the thesis; rerunning the current code does not recreate every historical experiment. Older notes in `docs/` may describe earlier versions; the final thesis and this README describe the submitted project state.
