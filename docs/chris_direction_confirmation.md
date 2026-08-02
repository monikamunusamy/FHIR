# Direction Check Before Sharing Project Structure

## Purpose Of This Note

This note is prepared before sending the full project structure to Chris. The goal is to confirm whether my current implementation is aligned with the thesis direction and with the suggestions from the last discussion.

I want to ask Chris to correct me if I am going in the wrong direction before I continue with the next implementation step.

## Reference From Last Discussion

The handwritten note from the last discussion highlights these points:

![Last discussion notes](images/chris_discussion_notes_correct_readable.png){width=70%}

My understanding of the points from the note:

- I need a clear thesis structure.
- I should include results from prompting language models.
- The `QuestionnaireResponse` should come from the `Questionnaire` schema.
- I should use Ollama or local language models where possible.
- Visual realism is important.
- Visual-language models should be part of the evaluation.
- The work should compare language model output against prompt/check output.
- The system should be able to read an image and produce structured JSON.

## How My Current Project Matches This Direction

The current project is built around the same idea:

```text
FHIR Questionnaire schema
        |
        v
Synthetic clinical case values
        |
        +--> Realistic PDF clinical form
        |
        +--> FHIR QuestionnaireResponse JSON
        |
        v
Validation and extraction benchmark
```

This means the generated PDF and the generated FHIR response come from the same source values.

The PDF is the artificial paper version.

The FHIR `QuestionnaireResponse` is the structured label or ground truth.

The extraction benchmark will later compare OCR, Ollama, or visual-language model outputs against this FHIR ground truth.

## Current Implemented Work

The current implementation includes:

- selection of a five-page Parkinson clinical form packet,
- Rust-based synthetic case generation,
- Rust-based PDF form generation,
- FHIR `Questionnaire` schema,
- FHIR `QuestionnaireResponse` generation,
- FHIR-to-PDF mapping JSON,
- browser-based mapping editor,
- schema validation,
- mapping coverage validation,
- quality-control validation,
- extraction benchmark scaffold.

The selected form pages are:

```text
Page 1 - Patient, date, medication, and contents checklist
Page 2 - Stimulation parameters and clinical summary scores
Page 3 - MDS-UPDRS assessment sheet
Page 4 - MDS-UPDRS Part IV
Page 5 - Freezing of Gait score
```

## Mapping Explanation

The mapping file connects the structured FHIR value to its visual position on the PDF.

Each mapping entry connects:

```text
FHIR linkId -> generated case source path -> PDF coordinate
```

Example:

```json
{
  "id": "page1.patient-id",
  "fhirLinkId": "page-1.patient-id",
  "sourcePath": "case_id",
  "pdfKey": "HEADER_FIELDS[0].id",
  "type": "string",
  "x": 430,
  "y": 55,
  "width": 105
}
```

This means:

```text
FHIR knows what the value means.
The case data knows what value should be generated.
The PDF coordinate knows where the value should be written.
```

## Validation Status

The latest technical validation passes:

```text
cargo check --bins                         PASS
validate_questionnaire_response_schema     PASS
validate_mapping_coverage                  PASS
benchmark_extraction_rust identity mode    PASS, F1 = 1.000
```

Latest checked run:

```text
rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01
```

## My Current Understanding

I believe I am on the right track because the current project already implements the first major part of the thesis:

```text
Generate artificial FHIR responses and simulate them visually on paper.
```

The current generator creates both:

- the realistic-looking PDF form,
- the matching FHIR `QuestionnaireResponse`.

The mapping editor explains how the structured FHIR data is connected to the PDF/image output.

## What Is Still Missing

The next part should focus more on extraction and evaluation:

- render generated PDFs as images,
- use OCR, Ollama, or visual-language models to extract values,
- ask the model to return structured JSON,
- compare the model JSON against the FHIR `QuestionnaireResponse`,
- report precision, recall, F1, exact-match cases, and field-level errors,
- compare different prompts or models.

So, after the current project structure is accepted, I should continue toward:

```text
image/PDF input -> model extraction -> JSON output -> comparison with FHIR ground truth
```

## Question For Chris

Before I continue, I want to confirm:

1. Is this project direction aligned with the thesis expectation?
2. Is the FHIR-to-PDF mapping format understandable?
3. Should the next step focus on Ollama/local visual-language model extraction?
4. Should I compare multiple prompting strategies or first implement one stable extraction workflow?
5. Is the current five-page clinical packet enough for the first complete thesis experiment?

## Short Message To Send To Chris

Dear Chris,

I rechecked the notes from our last discussion and compared them with my current implementation. My understanding is that the thesis should connect a FHIR `Questionnaire` schema to generated `QuestionnaireResponse` data, simulate those responses visually on realistic paper forms, and then use OCR / Ollama / visual-language models to extract the information back into structured JSON for comparison.

At the moment, I have implemented the first major part: a Rust-based pipeline that generates synthetic Parkinson clinical cases, renders them into realistic PDF forms, and creates matching FHIR `QuestionnaireResponse` files. I also created a FHIR-to-PDF mapping JSON and a local mapping editor to show where each FHIR field is placed on the form.

The latest technical checks pass: schema validation, mapping coverage validation, and the extraction benchmark identity baseline.

Before I continue with the extraction/evaluation part, could you please confirm whether this direction is correct? In particular, I would like to know if the mapping format is understandable and whether the next step should be focused on Ollama/local visual-language model extraction and comparison against the FHIR ground truth.

Best regards,  
Monika

