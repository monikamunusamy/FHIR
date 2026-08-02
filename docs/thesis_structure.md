# Proposed Thesis Structure

## Working Title

Synthetic FHIR-Based Clinical Form Generation And Evaluation For Parkinson Assessment Documents

## 1. Introduction

- Clinical assessment forms contain important information but are often stored as scanned PDFs or images.
- Handwriting, checkboxes, tables, and different layouts make automatic extraction difficult.
- This thesis builds a synthetic data generation pipeline to support testing and benchmarking of extraction methods.

## 2. Background

- Parkinson clinical assessment forms.
- FHIR `Questionnaire`.
- FHIR `QuestionnaireResponse`.
- Document image understanding.
- Prompting language models.
- Visual language models.
- Synthetic data for evaluation.

## 3. Requirements

- Generate realistic-looking clinical form PDFs.
- Generate valid structured data for the same forms.
- Keep the PDF and structured data consistent.
- Use a mapping format between FHIR fields and PDF coordinates.
- Produce multiple cases with clinically plausible variation.
- Support evaluation of extraction models.

## 4. System Architecture

Main components:

- Rust case generator.
- Rust PDF renderer.
- Rust FHIR `QuestionnaireResponse` generator.
- Mapping editor.
- Rust quality-control validator.
- Benchmark/evaluation layer.

Data flow:

```text
FHIR Questionnaire schema
        |
        v
Synthetic case values
        |
        +--> FHIR QuestionnaireResponse JSON
        |
        +--> PDF/image clinical form rendering
        |
        v
Quality control and model-evaluation benchmark
```

## 5. FHIR Model

Explain:

- `Questionnaire` is the clinical schema.
- `QuestionnaireResponse` is one completed patient/case response.
- Each field is identified by a `linkId`.
- The `linkId` is used to connect FHIR, generated values, and PDF placement.

Example:

```text
Questionnaire linkId: page-4.part-iv-total
Generated value: 4
PDF coordinate: page 4, x/y position
QuestionnaireResponse answer: valueInteger = 4
```

## 6. Mapping Editor

Explain:

- The mapping editor shows the PDF page preview.
- Blue boxes represent mapped output positions.
- Each mapped field has:
  - FHIR `linkId`,
  - source path in generated case data,
  - PDF renderer key,
  - page coordinate.
- This helps adjust the visual layout without changing code every time.

## 7. Synthetic Data Generation

Explain the generated values:

- Case ID.
- Examination date.
- Operation date.
- Birth date.
- Medication times.
- DBS stimulation values.
- MoCA and Mattis scores.
- MDS-UPDRS scores.
- FOG scores.
- Page 2 summary fields.

Explain why values must be plausible:

- Dates must follow a realistic timeline.
- Medication/stimulation values must use valid units.
- FOG totals must match cell scores.
- MDS-UPDRS totals must match item scores.

## 8. PDF Rendering

Explain:

- The Rust renderer uses scanned/blank page previews as page backgrounds.
- It places generated values on the correct PDF coordinates.
- It generates check marks, circles, numeric answers, and text values.
- The renderer produces one multi-page PDF per case.

## 9. Quality Control

Checks:

- 100 unique case IDs.
- PDFs exist for all cases.
- FHIR files exist for all cases.
- FHIR subject ID matches case ID.
- MDS-UPDRS totals match item values.
- FOG totals match row/column values.
- Score distributions are summarized.

Latest verified output:

```text
rendered_forms/id_date_batch/runs/rust-only-1784214001
```

## 10. Prompting And Model Evaluation

Evaluation idea:

- Use generated PDFs/images as input.
- Ask OCR/LLM/visual-language models to extract values.
- Save output as JSON.
- Compare model JSON against FHIR ground truth.

Metrics:

- Precision.
- Recall.
- F1 score.
- Exact-match rate.
- Page-wise error count.
- Field-wise error count.

## 11. Experiments

Suggested experiments:

- Identity baseline: FHIR truth compared with itself.
- Prompt comparison: compare different extraction prompts.
- Model comparison: compare Ollama/local models against other visual-language models.
- Visual realism review: ask evaluators whether generated forms look plausible.

## 12. Results

Include:

- Example generated PDF pages.
- Example FHIR `QuestionnaireResponse`.
- Mapping editor screenshot.
- Quality-control summary.
- Benchmark results table.

## 13. Discussion

Discuss:

- Whether FHIR mapping improved traceability.
- Which pages/fields are hardest.
- How realistic the generated PDFs are.
- Limitations of handwriting generation.
- Limitations of synthetic clinical data.

## 14. Future Work

- Improve handwriting realism.
- Add more clinical forms.
- Add real-human visual review.
- Add stronger visual-language-model extraction.
- Replace or improve extraction benchmark in Rust.
- Add more formal schema validation between `Questionnaire` and `QuestionnaireResponse`.
