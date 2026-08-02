# Professor Corrections Action Plan

This file converts the handwritten correction notes into concrete thesis and implementation tasks.

## Corrections From The Meeting Note

1. Define the thesis structure clearly.
2. Read and cite work about prompting language models.
3. Explain how a FHIR `QuestionnaireResponse` is generated from a FHIR `Questionnaire` schema.
4. Use Ollama/local models for visual realism or extraction experiments.
5. Include visual language models in the evaluation plan.
6. Compare large-language-model prompts.
7. Check model outputs against JSON ground truth and PDF/image inputs.

## Current Completed Technical Work

- The main synthetic generation pipeline is now Rust-only.
- Rust generates 100 synthetic clinical cases.
- Rust renders all selected PDF pages.
- Rust creates one FHIR `QuestionnaireResponse` per case.
- Rust writes manifest files and quality-control reports.
- Rust validates consistency between generated values and FHIR outputs.
- Rust validates generated `QuestionnaireResponse` answer paths against the FHIR `Questionnaire` schema.
- A mapping editor exists for connecting FHIR fields, generated case data, and PDF coordinates.

Latest verified run:

```text
rendered_forms/id_date_batch/runs/rust-only-1784214001
```

Quality-control result:

```text
PASS, 100 cases, 0 errors, 0 warnings
```

## Thesis Structure To Use

1. **Introduction**
   - Problem: clinical form data is difficult to digitize because forms are scanned, handwritten, and variable.
   - Goal: create synthetic but structured clinical forms for testing extraction systems.

2. **Background**
   - FHIR `Questionnaire` and `QuestionnaireResponse`.
   - Clinical form digitization.
   - Prompting language models.
   - Visual language models and document understanding.
   - Synthetic data generation for medical-form pipelines.

3. **System Design**
   - Rust synthetic case generator.
   - FHIR ground-truth generator.
   - PDF/image renderer.
   - Mapping editor.
   - Quality-control validator.

4. **FHIR Mapping**
   - Explain why FHIR is used as the structured truth layer.
   - Show how each clinical form field is represented as a FHIR `linkId`.
   - Explain mapping:

```text
FHIR Questionnaire item -> generated case value -> PDF coordinate -> QuestionnaireResponse answer
```

5. **Synthetic Clinical Form Generation**
   - IDs and dates.
   - DBS/stimulation values.
   - MDS-UPDRS values.
   - FOG score values.
   - Page 2 summary scores.
   - Handwriting and marks.

6. **Evaluation Method**
   - Generate PDF/image forms.
   - Run OCR, LLM, or visual language model extraction.
   - Save prediction JSON.
   - Compare prediction JSON against FHIR `QuestionnaireResponse` ground truth.
   - Report precision, recall, F1, exact match, and page-wise errors.

7. **Experiments**
   - Identity baseline: FHIR truth vs FHIR truth.
   - Prompt comparison: different prompts on the same PDF images.
   - Model comparison: local Ollama models vs other visual-language models.
   - Visual realism comparison: generated forms vs original examples.

8. **Discussion**
   - What works.
   - Limitations of synthetic handwriting.
   - Limitations of prompt-based extraction.
   - Clinical realism concerns.

9. **Conclusion And Future Work**
   - Improve handwriting realism.
   - Expand form coverage.
   - Add more models.
   - Add human/doctor evaluation of realism.

## Questionnaire To QuestionnaireResponse Explanation

The `Questionnaire` defines the schema:

```text
linkId: page-1.patient-id
type: string
text: Patient ID
```

The generated case data provides the value:

```text
case_id = 785845
```

The `QuestionnaireResponse` stores the answer:

```json
{
  "linkId": "patient-id",
  "answer": [
    {
      "valueString": "785845"
    }
  ]
}
```

This means the FHIR file is the machine-readable truth, while the PDF is the human-looking visual version of the same data.

## Prompting And Visual Model Experiments

For each generated case:

1. Convert or render the PDF pages to images.
2. Send images to a model with a selected extraction prompt.
3. Ask the model to return JSON only.
4. Normalize the model JSON into canonical field paths.
5. Compare against FHIR ground truth.

Example models to test:

- Local Ollama vision-capable model, if available.
- OCR plus text-only LLM.
- Commercial or hosted visual language model, if allowed by data policy.

## Prompt Comparison Design

Use the same case images with multiple prompt styles:

- Prompt A: short extraction prompt.
- Prompt B: strict FHIR-field prompt.
- Prompt C: page-by-page table prompt.
- Prompt D: chain-of-checking prompt that asks the model to verify totals.

Compare:

- Field precision.
- Field recall.
- F1 score.
- Exact-match cases.
- Common error types.
- Which page is most difficult.

## Immediate Next Tasks

- Add Rust or documented model-extraction workflow for Ollama.
- Create 3-4 prompt templates for extraction experiments.
- Run a small pilot on 5 cases before running all 100.
- Add screenshots of:
  - mapping editor,
  - generated PDF,
  - FHIR JSON,
  - QC summary,
  - benchmark/evaluation output.

## New Technical Artifact Added

Rust schema validator:

```bash
cargo run --bin validate_questionnaire_response_schema
```

Latest result:

```text
Questionnaire schema validation: PASS
rendered_forms/id_date_batch/runs/rust-only-1784214001/questionnaire_schema_validation.md
```
