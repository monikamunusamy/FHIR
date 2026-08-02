# Visual Model And Prompt Evaluation Plan

## Purpose

This evaluation checks whether models can read the generated clinical PDFs/images and recover the structured values stored in FHIR `QuestionnaireResponse`.

The important comparison is:

```text
model extracted JSON vs FHIR QuestionnaireResponse ground truth
```

## Inputs

- Generated PDF case files:

```text
rendered_forms/id_date_batch/runs/<run-id>/use_case_XXX_ID.pdf
```

- Generated FHIR ground truth:

```text
rendered_forms/id_date_batch/runs/<run-id>/fhir_responses/
```

- Optional page images rendered from PDFs.

## Model Categories

### OCR + Text LLM

1. Run OCR on the PDF/image.
2. Send OCR text to a language model.
3. Ask the model to produce JSON.

Strength:

- Easy to inspect.

Weakness:

- Handwriting and table alignment may be lost.

### Visual Language Model

1. Send page image directly to a vision-capable model.
2. Ask the model to extract values into JSON.

Strength:

- Can use layout and visual context.

Weakness:

- Can hallucinate fields or misread handwriting.

### Ollama / Local Model

Use if a local vision-capable model is installed. The goal is to test whether local models can read the generated forms without sending data externally.

Example workflow:

```text
PDF page image -> Ollama model -> predicted JSON -> benchmark against FHIR truth
```

## Prompt Comparison

Run the same case images through multiple prompts:

| Prompt | Goal |
|---|---|
| A Short extraction | Minimal instruction |
| B FHIR strict | Must return only known FHIR linkIds |
| C Page-by-page | Extract one page at a time |
| D Verification | Extract values and check totals |

## Output Format

The model should return flat JSON:

```json
{
  "page-1.patient-id": "785845",
  "page-1.exam-date": "2022-01-16",
  "page-4.part-iv-total": 3,
  "page-5.fog-total-a": 5
}
```

or a valid FHIR `QuestionnaireResponse`.

## Metrics

- Precision: how many extracted fields are correct.
- Recall: how many ground-truth fields were found.
- F1 score: balanced precision/recall.
- Exact-match rate: how many cases are completely correct.
- Page-wise error count.
- Field-wise error count.

## Minimum Pilot Experiment

Start small:

- 5 generated cases.
- 5 pages per case.
- 2 prompt styles.
- 1 local/Ollama model if available.
- 1 benchmark report.

Then scale to all 100 cases.

## Risks

- Models may return invalid JSON.
- Models may invent values.
- Visual models may miss small handwritten text.
- OCR may confuse grid lines, checkboxes, and handwritten numbers.

## Mitigation

- Use strict JSON-only prompts.
- Validate output JSON before benchmarking.
- Use known FHIR linkIds only.
- Compare totals against item-level scores.
- Report hallucinated fields separately as false positives.
