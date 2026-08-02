# Extraction Benchmark

This is the technical evaluation layer for the thesis pipeline.

The generation pipeline already creates:

1. synthetic case data,
2. rendered PDF forms,
3. FHIR `QuestionnaireResponse` files,
4. validation and quality-control reports.

The benchmark layer compares **extracted structured data** against the FHIR
ground truth. This is the step needed before comparing OCR/LLM/deep-learning
architectures.

## Ground Truth

The ground truth is the generated FHIR output:

```text
rendered_forms/id_date_batch/runs/<run-id>/fhir_responses/
```

Every answer is flattened into a canonical path such as:

```text
page-1.patient-id
page-2.dbs-left.left-amplitude-ma
page-3.mds-updrs-part-iii.3.7b.3.7b-a
page-4.part-iv-total
page-5.fog-total-a
```

## Prediction Format

An extraction system can output either:

- FHIR `QuestionnaireResponse` JSON, or
- a flat JSON object mapping canonical paths to values.

Example flat prediction:

```json
{
  "page-1.patient-id": "785845",
  "page-1.exam-date": "2022-01-16",
  "page-4.part-iv-total": 3
}
```

## Run Identity Baseline

This verifies the benchmark machinery by comparing FHIR truth against itself:

```bash
python3 benchmark_extraction.py \
  --truth-dir rendered_forms/id_date_batch/runs/run-1783670016/fhir_responses \
  --pred-dir rendered_forms/id_date_batch/runs/run-1783670016/fhir_responses \
  --out-dir rendered_forms/id_date_batch/runs/run-1783670016/benchmark_identity
```

Expected result:

```text
precision = 1.0
recall = 1.0
f1 = 1.0
exact match = 100%
```

## Future Use

For model benchmarking:

1. run an OCR/LLM/deep-learning extractor on the generated PDFs,
2. save one prediction JSON per case,
3. run `benchmark_extraction.py` with that prediction directory,
4. compare precision, recall, F1, exact-match rate, and page-wise errors.

This enables the thesis evaluation:

```text
pipeline without artificial data
vs.
pipeline with artificial data
```

The benchmark report files are:

```text
benchmark_summary.md
benchmark_report.json
```
