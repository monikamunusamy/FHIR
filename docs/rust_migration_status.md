# Rust Migration Status

## Current main command

```bash
cargo run --bin generate_id_date_batch_rust
```

## Implemented in Rust

- Synthetic case generation for 100 cases.
- Patient IDs, dates, medication times, DBS stimulation values, cognitive scores, page 2 summary values, MDS-UPDRS values, MDS-UPDRS Part IV values, and FOG values.
- PDF rendering for all five selected clinical pages.
- Page background embedding using Rust `printpdf` and JPEG-compressed page preview images.
- Placement of IDs, dates, medication values, stimulation values, checklist marks, MDS-UPDRS scores, Part IV values, and FOG marks.
- FHIR `QuestionnaireResponse` generation for each case.
- FHIR answer typing, including `valueString`, `valueDate`, `valueTime`, `valueInteger`, `valueDecimal`, and `valueBoolean`.
- Quality-control validation for generated PDFs and FHIR files.
- Quality-control reports:
  - `validation_report.json`
  - `quality_control_report.json`
  - `quality_control_summary.md`
- Latest-run pointer:
  - `rendered_forms/id_date_batch/latest_run.json`

## Rust-only thesis pipeline

The documented thesis pipeline is Rust-based. Case generation, PDF rendering, FHIR `QuestionnaireResponse` writing, validation, local VLM extraction orchestration, benchmarking, and the mapping-editor static server are all started through Rust commands.

The browser mapping editor itself is a static HTML/JavaScript tool. It is served locally with:

```bash
cargo run --bin serve_mapping_editor_rust -- --port 8001
```

Legacy prototype scripts are not part of the described thesis method or reproducible pipeline.

## Latest verified Rust-only run

```text
rendered_forms/id_date_batch/runs/rust-only-1784214001
```

Result:

- 100 PDFs generated.
- 100 FHIR `QuestionnaireResponse` files generated.
- Rust quality control: PASS.
- Run size: about 66 MB.

## Remaining refinement work

The pipeline is Rust-only, but the new Rust renderer is a first complete version. The next improvement work is visual quality:

- Improve handwritten appearance beyond built-in PDF fonts.
- Tune exact placement against original clinical references.
- Add preview PNG generation from Rust if needed for quick visual review.
- Keep PDF file sizes small while preserving readability.
