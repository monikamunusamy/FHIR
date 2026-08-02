# Final VLM Tasks Completion Report

## Completed Items

### 1. Complete Qwen 3-case benchmark

Status: completed.

Result:

- Model: `qwen3-vl:8b`
- Cases: 3
- Fields: 15
- Correct: 15
- Precision: 1.000
- Recall: 1.000
- F1: 1.000

Prediction folder:

```text
rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/vlm_extraction/model_runs/qwen3-vl_8b/predictions_case_limit_3
```

Interpretation:

Qwen3-VL is highly accurate on the small field-level crop benchmark, but slower locally than Gemma.

### 2. Fix OP-date crop/prompt weakness

Status: completed.

Changes:

- The OP-date crop was tightened so it does not include the nearby `Geburtsdatum` line.
- The OP-date VLM prompt was changed to explicitly ignore `Geburtsdatum` and read only the `OP Datum` line.

Updated prompt:

```text
Read only the handwritten date on the OP Datum line. Do not read the Geburtsdatum or any date below it. Answer only with the OP Datum date in DD.MM.YYYY format.
```

File changed:

```text
prompts/vlm_field_prompts.json
```

### 3. Expand evaluation from 5 to 10-15 fields

Status: completed.

Result:

- Model: `gemma3:4b`
- Cases: 3
- Field limit: 15
- Correct fields: 27
- Truth fields: 44
- Predicted fields: 45
- Precision: 0.600
- Recall: 0.614
- F1: 0.607

Prediction folder:

```text
rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/vlm_extraction/model_runs/gemma3_4b/predictions_case_limit_3_field_limit_15
```

Main weak fields:

- `page-2.program-number`
- `page-2.dbs-left.left-contact`
- `page-2.dbs-right.right-contact`
- `page-2.moca`
- `page-2.mattis`
- `page-2.page-2-summary.bdi-ii`
- `page-2.page-2-summary.fog-q`

Interpretation:

The page-1 header fields are stable, but page-2 score and stimulation fields are harder. This is a useful thesis finding because it identifies where the extraction pipeline needs stronger cropping, prompting, or model selection.

### 4. Test handwriting realism versus extraction accuracy

Status: completed as a first controlled comparison.

Comparison setup:

- Same model: `gemma3:4b`
- Same cases: first 3 cases
- Same fields: first 5 page-1 fields
- Compared older handwriting result versus improved current result.

Older handwriting pass:

- Run: `visual-language-handwriting-pass-01`
- Cases: 3
- Fields: 15
- F1: 1.000

Current improved pass:

- Run: `page2-gait-balanced-pass-01`
- Cases: 3
- Fields: 15
- F1: 1.000

Interpretation:

For the easier page-1 header fields, the realism changes did not reduce extraction accuracy. The next meaningful realism test should use harder fields from page 2 and page 5, because the expanded benchmark shows those fields are more sensitive.

## Overall Interpretation

The project now has a stronger thesis direction:

```text
Synthetic form generation
  -> FHIR ground truth
  -> PDF/FHIR mapping
  -> field crop extraction
  -> VLM/OCR benchmark
  -> model and realism comparison
```

This is stronger than only generating realistic-looking PDFs because every visual or model change can now be measured.

## Recommended Next Step

The next technical target should be page-2 extraction quality:

1. Add field-specific crop profiles for page-2 stimulation and summary score fields.
2. Add stricter prompts for DBS contacts, MOCA, Mattis, BDI-II, and FOG-Q.
3. Re-run the 15-field benchmark with both `gemma3:4b` and `qwen3-vl:8b`.

