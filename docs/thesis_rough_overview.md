# Rough Thesis Overview

## Working Title

FHIR-Based Generation and Evaluation of Synthetic Clinical Questionnaire Forms

## Core Research Idea

The thesis investigates whether structured synthetic clinical data can be transformed into realistic form-like PDFs and then evaluated through VLM/OCR extraction against FHIR ground truth.

## Research Pipeline

```text
Synthetic case data
  -> FHIR QuestionnaireResponse
  -> PDF/image clinical form
  -> FHIR-to-PDF mapping
  -> VLM/OCR extraction
  -> Benchmark against FHIR truth
```

## Possible Thesis Chapters

### 1. Introduction

- Motivation for synthetic clinical questionnaire data.
- Need for structured ground truth.
- Challenge of realistic clinical form generation and extraction.

### 2. Background

- FHIR and QuestionnaireResponse.
- Clinical questionnaire forms used in the project.
- OCR and visual language models for document extraction.
- Synthetic data and privacy-preserving evaluation.

### 3. Methodology

- Synthetic case value generation.
- FHIR response generation.
- PDF form rendering.
- Mapping between FHIR resources and PDF coordinates.
- VLM extraction and benchmarking design.

### 4. Implementation

- Rust-based generation pipeline.
- Folder and project structure.
- Mapping editor and mapping JSON.
- VLM extraction runner with Ollama.
- Benchmarking tool.

### 5. Experiments

- Generated 10-case form batch.
- Field-level extraction experiment.
- Gemma3:4b baseline.
- Qwen3-VL:8b comparison.
- Accuracy/F1 comparison.

### 6. Results

- Gemma3:4b: 10 cases, 50 fields, F1 0.920.
- Qwen3-VL:8b: 3 cases, 15 fields, F1 1.000.
- Main limitation: runtime and field-specific confusion, especially close-by date fields.

### 7. Discussion

- What worked well.
- Why mapping improved extraction.
- Trade-off between model quality and runtime.
- Visual realism versus machine readability.
- Limits of current handwriting generation.

### 8. Future Work

- Expand benchmark fields.
- Test more pages and more form types.
- Improve handwriting realism in a controlled way.
- Compare extraction accuracy before and after realism improvements.
- Evaluate stronger document-specific models if compute allows.

