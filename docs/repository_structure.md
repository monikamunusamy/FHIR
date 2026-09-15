# Repository Structure

This repository is kept as the reproducible source for the thesis implementation. It should contain the code, mappings, prompts, questionnaire definitions, template assets, mapping editor, selected figures, and technical documentation needed to regenerate and evaluate the synthetic clinical form data.

Large generated runs, weekly meeting notes, temporary Overleaf drafts, presentation exports, local benchmark outputs, and personal working files should stay outside GitHub. They can be regenerated locally when needed.

## Tracked Project Files

| Path | Purpose | Keep in GitHub |
| --- | --- | --- |
| `src/bin/` | Rust command-line programs for generation, rendering, FHIR writing, validation, VLM extraction, and benchmarking. | Yes |
| `mapping/pdf_fhir_mapping.json` | Connects FHIR `linkId`s, generated case paths, renderer keys, page numbers, and PDF coordinates. | Yes |
| `prompts/` | Field-specific VLM prompts and local model candidate metadata. | Yes |
| `questionnaires/` | FHIR questionnaire definitions and selected form field structure. | Yes |
| `templates/` | Blank and cleaned form page templates used by the renderer and mapping editor. | Yes |
| `tools/mapping_editor/` | Browser-based editor for inspecting and adjusting mapped field coordinates. | Yes |
| `figures/` | Selected figures used in the thesis or README. | Yes, only selected figures |
| `docs/` | Technical documentation explaining the thesis pipeline and reproducibility. | Yes, only technical docs |
| `Cargo.toml`, `Cargo.lock` | Rust project configuration and dependency lock file. | Yes |
| `README.md` | Main project explanation and run instructions. | Yes |

## Local-Only Files

| Path or Pattern | Why it is excluded |
| --- | --- |
| `dataset/`, `cases/`, `rendered_forms/`, `outputs/` | Generated data and full run outputs can be recreated locally and are too large/noisy for GitHub. |
| `meeting_outputs/` | Weekly meeting material and personal progress exports are not part of the reproducible source. |
| `tmp/` | Temporary preview and debugging files. |
| `target/`, `target 2/` | Rust build artifacts. |
| `overleaf_thesis*/`, `overleaf_thesis*.zip`, `overleaf_thesis*.tex` | Local thesis drafts and export packages. |
| `docs/build_*.py`, `docs/*_rendered/` | Temporary document-building scripts and rendered document previews. |
| `assets/handwriting/`, `assets/o_marks/`, `assets/x_marks/` | Local handwriting/font experiments and old mark assets that are not required by the current Rust pipeline. |
| `*.pptx`, `*.docx` | Generated presentation and document exports. |

## Current Clean Repository Intention

The repository should show the implemented software-engineering contribution:

1. Synthetic case values are generated in Rust.
2. The same values are written into FHIR `QuestionnaireResponse` files.
3. The PDF renderer places the values on selected clinical form templates.
4. The mapping layer connects clinical meaning to PDF coordinates.
5. The VLM runner crops mapped fields and sends them to local models through Ollama.
6. The benchmark compares predictions against FHIR ground truth.

This structure keeps the GitHub project understandable for supervisors and reproducible for technical review.
