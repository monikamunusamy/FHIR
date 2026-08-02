# Versioned generated outputs

The Rust batch command creates a new isolated output directory for every run:

```text
rendered_forms/id_date_batch/
├── latest_run.json
└── runs/
    └── run-<unix-timestamp>/
        ├── rust_manifest_input.json
        ├── id_date_manifest.json
        ├── id_date_manifest.csv
        ├── pdf_render_audit.json
        ├── validation_report.json
        ├── quality_control_report.json
        ├── quality_control_summary.md
        ├── use_case_*.pdf
        ├── fhir_responses/
        └── previews/
```

Run the pipeline with:

```bash
cargo run --bin generate_id_date_batch_rust
```

`latest_run.json` is updated only after PDF generation, FHIR generation, and
validation all succeed. It contains the current run directory and report paths.

For a repeatable named run, set `FHIR_RUN_ID`:

```bash
FHIR_RUN_ID=professor-review cargo run --bin generate_id_date_batch_rust
```

Run IDs should be unique. Existing historical files in the former shared
`rendered_forms/id_date_batch/` directory are retained but are not included in
new validation runs.
