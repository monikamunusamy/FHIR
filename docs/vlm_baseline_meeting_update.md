# VLM Baseline Meeting Update

## What changed today

The evaluation pipeline now runs a real local visual-language extraction test with Ollama instead of only preparing dry-run prompts.

Implemented in Rust:

- `src/bin/run_vlm_extraction_rust.rs`
  - renders generated PDF pages to images;
  - uses the PDF/FHIR mapping coordinates to crop individual answer fields;
  - sends each cropped field image with a field-specific prompt to a local Ollama vision model;
  - writes extracted predictions as JSON.

- `src/bin/benchmark_extraction_rust.rs`
  - compares extracted values against the generated FHIR `QuestionnaireResponse`;
  - normalizes date/time formats before scoring;
  - supports a focused `--predicted-only` mode for small VLM smoke tests.

## Why this matters

The mapping is no longer only a visual editor concept. It is now used directly by the extraction/evaluation code:

1. FHIR `QuestionnaireResponse` stores the ground-truth clinical values.
2. Mapping JSON connects each FHIR `linkId` to a PDF page and coordinate.
3. The VLM runner uses those coordinates to crop the correct field from the rendered PDF.
4. Ollama reads the cropped field image.
5. The benchmark compares Ollama's output back to the FHIR ground truth.

## Result

Small-batch baseline:

- Model: `gemma3:4b` through Ollama
- Cases: 10 generated clinical forms
- Fields per case: 5 page-1 fields
- Total fields evaluated: 50
- Correct fields: 46
- Precision: 0.920
- Recall: 0.920
- F1: 0.920

Output files:

- Run folder: `rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01`
- Predictions: `rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/vlm_extraction/predictions`
- Benchmark summary: `rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/extraction_benchmark_summary.md`
- Benchmark report: `rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/extraction_benchmark_report.json`

## Current limitation

The remaining errors are concentrated in one field:

- `page-1.op-date`

The model sometimes reads the nearby `Geburtsdatum` value instead of the OP date. This is useful because the issue is now localized: ID, exam date, birth date, and Motilium time are stable in the 10-case test.

## Next technical step

Improve the OP date extraction by testing:

- a tighter OP-date crop;
- a prompt that explicitly says "ignore Geburtsdatum below";
- a two-stage crop strategy where the label and only the answer line are visible;
- then rerun the same benchmark to check whether the F1 improves.

