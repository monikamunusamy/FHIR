# Ollama / Visual-Language Evaluation Layer

## Why Chris Shared The Previous Notebook

Chris's notebook is an example of the previous evaluation approach. It loads visual-language or document-question-answering models, asks field-specific questions on clinical form images, compares the model answers against ground-truth labels, and saves the results.

The notebook structure is:

```text
form image
    |
    v
field-specific prompt/question
    |
    v
visual-language model prediction
    |
    v
compare prediction with ground truth label
```

In the previous notebook, the ground truth was read from:

```text
labels.tsv
```

In this thesis project, the ground truth is now:

```text
FHIR QuestionnaireResponse
```

So the adapted evaluation structure is:

```text
generated PDF/page image
    |
    v
Ollama or visual-language model prompt
    |
    v
predicted JSON value
    |
    v
compare against FHIR QuestionnaireResponse ground truth
```

## What Was Implemented

The previous notebook idea has been adapted into the Rust project.

New files:

```text
prompts/vlm_field_prompts.json
src/bin/run_vlm_extraction_rust.rs
docs/ollama_vlm_evaluation.md
```

## Prompt Definition File

The prompt file defines one prompt per clinical field:

```text
prompts/vlm_field_prompts.json
```

Each entry contains:

```text
field name
FHIR path
PDF page number
expected value type
visual-language prompt
```

Example:

```json
{
  "field": "moca",
  "fhirPath": "page-2.moca",
  "page": 2,
  "type": "integer",
  "prompt": "What is the value for MOCA? Answer only with a single number between 0 and 30."
}
```

This follows Chris's notebook style, where each field is extracted with a focused question.

## Rust VLM/Ollama Runner

The Rust runner is:

```text
src/bin/run_vlm_extraction_rust.rs
```

It performs:

1. Reads the latest generated run.
2. Reads the VLM prompt definition file.
3. Finds generated case PDFs.
4. Renders needed PDF pages into PNG images using `pdftoppm`.
5. Sends each image and field prompt to a local Ollama visual-language model.
6. Saves predicted values as JSON.
7. Produces prediction files compatible with the Rust benchmark.

Output folder:

```text
rendered_forms/id_date_batch/runs/<run-id>/vlm_extraction/
```

Important outputs:

```text
vlm_prompt_plan.json
vlm_extraction_plan.md
page_images/
predictions/
vlm_extraction_run_report.json
```

## Dry-Run Mode

Dry-run mode creates the evaluation plan without calling Ollama.

Run:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
cargo run --bin run_vlm_extraction_rust -- --dry-run
```

This is useful for checking:

- which cases will be evaluated,
- which fields will be asked,
- which pages are needed,
- which prompts will be sent to the model.

## Execute With Ollama

First make sure Ollama is running.

Example model options:

```bash
ollama pull llava
ollama serve
```

Then run:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
cargo run --bin run_vlm_extraction_rust -- --execute --model llava
```

For a quick test with only one case and a few fields:

```bash
cargo run --bin run_vlm_extraction_rust -- --execute --model llava --case-limit 1 --field-limit 5
```

## Benchmark Model Predictions

After predictions are created, compare them against FHIR ground truth:

```bash
cargo run --bin benchmark_extraction_rust \
  rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01 \
  rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/vlm_extraction/predictions
```

The benchmark reports:

```text
precision
recall
F1
exact-match cases
missing fields
incorrect fields
extra fields
```

## How This Satisfies The Next Thesis Step

This adds the missing evaluation layer after synthetic generation.

Before:

```text
Generate realistic forms + FHIR ground truth
```

Now:

```text
Generate realistic forms + FHIR ground truth
        |
        v
Ask Ollama / VLM to extract values from form images
        |
        v
Compare predictions against FHIR ground truth
```

This directly follows the idea from Chris's notebook, but uses this project's FHIR `QuestionnaireResponse` as the structured answer key.

## Status

Implemented:

- Rust VLM/Ollama extraction runner.
- Field-level prompt configuration.
- Dry-run evaluation plan.
- Prediction JSON format compatible with the existing benchmark.
- Connection to FHIR ground truth comparison.

Still pending:

- Start local Ollama service.
- Pull or select a visual-language model such as `llava`.
- Run the first real extraction test.
- Benchmark the predictions against FHIR ground truth.
- Compare prompts/models in the thesis results section.
