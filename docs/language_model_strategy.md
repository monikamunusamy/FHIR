# Language Model Strategy For Realistic Synthetic Clinical Forms

## Goal

Improve the project in a measurable way, not only visually.

The language-model work should answer two thesis questions:

1. Can we generate synthetic clinical forms that visually resemble scanned handwritten forms?
2. Can modern VLM/OCR models still extract the structured FHIR values from those forms?

## Important Safety Boundary

All generated documents remain synthetic research artifacts. The goal is visual realism for OCR/VLM evaluation, not clinical use, not patient care, and not deception.

## Current Baseline

Current implemented baseline:

- Generator: Rust PDF/image pipeline.
- Ground truth: FHIR `QuestionnaireResponse`.
- Mapping: PDF coordinates mapped to FHIR `linkId`.
- VLM extraction: Ollama local model.
- Current best local result: `gemma3:4b`.
- Test size: 10 cases, 5 page-1 fields per case.
- Result: 46 / 50 correct fields, F1 = `0.920`.
- Weak field: `page-1.op-date`, where the model sometimes reads nearby `Geburtsdatum`.

## Model Tracks

### Track A: Handwriting Generation / Visual Realism

These models are for producing more realistic handwriting images before placing them into the clinical form.

Recommended order:

1. **DiffusionPen**
   - Best candidate for style-conditioned handwritten text generation.
   - Uses a few handwriting samples to generate new text in similar style.
   - Good fit for our project because we already have handwriting references.
   - Risk: likely needs GPU/server setup; not ideal for quick Mac-only iteration.

2. **One-DM**
   - One-shot diffusion handwriting generation.
   - Useful if we have only one handwriting sample per style.
   - Strong research direction, but integration effort is higher.

3. **Handwriting Transformers**
   - Few-shot handwriting style imitation.
   - Older than diffusion methods but conceptually very close to our need.
   - Good fallback if DiffusionPen setup becomes too heavy.

4. **WordStylist**
   - Word-level latent diffusion handwriting generator.
   - Useful for isolated fields like ID, dates, times, and short clinical values.
   - Less ideal for full multi-line text, but our form mostly needs short field values.

5. **Current font/jitter pipeline**
   - Keep as the stable baseline.
   - Use as comparison against diffusion-based handwriting.

### Track B: VLM/OCR Extraction / Measurement

These models are for reading the generated forms and comparing extracted values against FHIR truth.

Recommended order:

1. **Qwen3-VL**
   - Strong next local/Ollama candidate.
   - Better OCR/document understanding direction than general small VLMs.
   - Test locally with `qwen3-vl:8b` first if Mac storage allows it.

2. **MiniCPM-V 2.6**
   - Strong OCR-oriented small VLM.
   - Practical local test through Ollama.
   - Good second local candidate after Qwen3-VL.

3. **PaddleOCR-VL**
   - Specialized document parser.
   - Strong for layout, tables, scanning, skew, illumination, and multilingual documents.
   - Best candidate if we decide to compare against a document-specific OCR/VLM pipeline.

4. **Mistral OCR 4**
   - Strong document OCR with bounding boxes, block classification, and confidence scores.
   - Good research comparison, especially for forms and handwritten content.
   - Cloud/API or enterprise/self-host path; use only with synthetic data and supervisor approval.

5. **TrOCR**
   - Specialized handwritten text recognition baseline.
   - Useful for cropped single-line fields.
   - Not a full document parser, but excellent for field-level handwriting recognition comparisons.

6. **Donut**
   - OCR-free document understanding model.
   - Good academic baseline for structured document extraction.
   - More training/integration work than direct Ollama VLM calls.

## Recommended Immediate Experiment

Do not start with a full generative handwriting model first. Start with a measurable VLM comparison:

1. Keep the current generated 10 forms.
2. Run extraction with:
   - `gemma3:4b` current baseline;
   - `qwen3-vl:8b`;
   - `minicpm-v:8b`.
3. Compare each model against the same FHIR ground truth.
4. Produce a table:

| Model | Cases | Fields | Correct | F1 | Notes |
|---|---:|---:|---:|---:|---|
| gemma3:4b | 10 | 50 | 46 | 0.920 | OP date sometimes confused with birth date |
| qwen3-vl:8b | TBD | TBD | TBD | TBD | Next test |
| minicpm-v:8b | TBD | TBD | TBD | TBD | Next test |

This gives Chris/professor a serious result immediately.

## Commands For Next Local Tests

Pull Qwen3-VL:

```bash
ollama pull qwen3-vl:8b
```

Run the existing Rust extraction:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
cargo run --bin run_vlm_extraction_rust -- --execute --model qwen3-vl:8b --case-limit 10 --field-limit 5
cargo run --bin benchmark_extraction_rust rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01 rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/vlm_extraction/predictions --predicted-only
```

Pull MiniCPM-V:

```bash
ollama pull minicpm-v:8b
```

Run the existing Rust extraction:

```bash
cd "/Users/monikam/Documents/New project/FHIR"
cargo run --bin run_vlm_extraction_rust -- --execute --model minicpm-v:8b --case-limit 10 --field-limit 5
cargo run --bin benchmark_extraction_rust rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01 rendered_forms/id_date_batch/runs/page2-gait-balanced-pass-01/vlm_extraction/predictions --predicted-only
```

## Recommended Thesis Story

The project is not only generating realistic forms. It is building an evaluation loop:

```text
Synthetic case data
  -> FHIR QuestionnaireResponse ground truth
  -> PDF/image clinical form renderer
  -> Mapping from FHIR linkId to PDF coordinate
  -> VLM/OCR extraction from generated form
  -> Benchmark extracted values against FHIR truth
```

This makes the thesis defensible because every visual improvement can be measured.

## Future Work

1. Run local model comparison with Qwen3-VL and MiniCPM-V.
2. Fix the OP-date crop/prompt weakness.
3. Add 10 more fields from page 2 and page 5.
4. Then introduce DiffusionPen or WordStylist handwriting generation on only 5-10 cases.
5. Compare extraction accuracy before and after handwriting realism improvement.

## Source Notes

The model shortlist is based on current public model/documentation pages:

- Qwen3-VL is available through Ollama with image input and 2B/4B/8B/30B/32B/235B variants.
- MiniCPM-V is a compact multimodal model family with local/llama.cpp support.
- PaddleOCR-VL is a document-specific OCR/VLM parser with structured JSON/Markdown output, layout parsing, table support, and robustness features for scanned or photographed documents.
- Mistral OCR 4 adds document parsing with bounding boxes, block classification, and confidence scores, including self-hosting options.
- One-DM, DiffusionPen, WordStylist, and Handwriting Transformers are research models for few-shot or one-shot handwriting generation.
