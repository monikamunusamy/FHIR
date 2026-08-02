# Tomorrow Meeting Oral Notes

## Short Opening

I want to explain the progress from last week in a technical way. Earlier, I was mainly focusing on making the generated clinical forms look realistic. Now I have improved the project direction: the form generation is connected to FHIR ground truth, mapping coordinates, and visual-language-model extraction. This means the work can be evaluated with accuracy numbers, not only by visual inspection.

## Slide 1: Project Status

I generated a synthetic clinical packet with five selected form pages. The values are synthetic, but they are structured and stored in a FHIR `QuestionnaireResponse`. The visible PDF is generated from the same values, so I can compare the PDF output and the FHIR data.

The main progress is that I now have a complete loop: generate data, render the PDF, extract values from the PDF using a visual language model, and compare the extracted values against FHIR.

## Slide 2: Research Loop

The pipeline is:

1. Synthetic case data is generated.
2. The same data is stored as a FHIR `QuestionnaireResponse`.
3. The values are rendered into the clinical PDF form.
4. The mapping file connects FHIR `linkId`s to PDF coordinates.
5. A VLM reads the mapped field crops.
6. The benchmark compares the model output to FHIR truth.

This makes the project measurable. If I improve handwriting realism later, I can test whether extraction accuracy becomes better or worse.

## Slide 3: What FHIR Does Here

FHIR is the structured truth layer. For example, the PDF might visually show the ID or date, but FHIR stores the actual generated value. The benchmark uses FHIR as the reference answer.

So FHIR is not just an export file. It is the central source used to validate whether the generated form and the extracted model result are correct.

## Slide 4: Why Mapping Is Needed

The mapping connects three things:

- the FHIR clinical field, for example `page-1.patient-id`;
- the generated case value, for example `case_id`;
- the PDF position, for example page, x, y, and width.

This is why Chris asked about mapping. It lets the system know where a clinical value belongs on the form and where to crop when asking the VLM to read the field.

## Slide 5: Real Generated Output

This slide shows the real generated five-page packet. The selected pages cover patient/medication information, stimulation and summary scores, MDS-UPDRS sections, Part IV, and FOG score.

The important point is that the forms are not manually filled. They are generated from structured synthetic values and linked to FHIR.

## Slide 6: VLM Field Crops

The VLM does not read the whole page directly. I use the mapping coordinates to crop each answer region first. This improves extraction because the model sees only the relevant field.

For example, the model receives a crop of the patient ID or medication time, plus a prompt asking it to answer only with the value.

## Slide 7: Model Comparison

I tested two local Ollama visual language models.

Gemma3:4b is practical and faster. On 10 cases and 50 fields, it achieved F1 0.920.

Qwen3-VL:8b is slower but more accurate in the smaller test. On 3 cases and 15 fields, it achieved F1 1.000.

This is useful because now I can compare model quality and runtime, not just visual realism.

## Slide 8: Project Structure

The project is organized by pipeline responsibility:

- `src/bin`: Rust tools for generation, VLM extraction, and benchmarking.
- `questionnaires`: FHIR questionnaire definitions.
- `mapping`: FHIR-to-PDF coordinate mapping.
- `templates`: blank/reference forms.
- `rendered_forms`: generated PDFs, FHIR responses, VLM outputs, reports.
- `meeting_outputs`: clean old/new results for presentation.
- `docs`: explanations, notes, model strategy, and thesis planning.

This structure makes it easier to explain the software engineering part.

## Slide 9: Thesis Structure And Next Work

The thesis can follow the pipeline:

1. Introduction: why synthetic clinical forms and extraction matter.
2. Background: FHIR, clinical questionnaires, and OCR/VLM models.
3. Method: synthetic data generation, PDF rendering, mapping, and evaluation.
4. Implementation: Rust pipeline and file organization.
5. Experiments: Gemma and Qwen extraction benchmarks.
6. Discussion: realism, limitations, and future improvements.

The next work is to expand the benchmark to more fields and then test how handwriting realism affects extraction accuracy.

## Likely Questions And Answers

### Why is mapping needed?

Mapping separates clinical meaning from visual placement. FHIR says what the field means; the mapping says where it appears on the PDF. This is needed both for rendering values and for cropping fields during VLM extraction.

### What exactly is FHIR doing?

FHIR stores the structured ground truth. Every generated visible value in the PDF has a corresponding FHIR value. The benchmark compares VLM extraction against this FHIR value.

### Why use visual language models?

Because the final output is an image/PDF form. The VLM simulates an extraction system reading the generated document, so we can measure whether the synthetic form remains machine-readable.

### Why is Qwen slower?

Qwen3-VL:8b is a larger vision model. It gives strong results in the small test, but local inference on the Mac is slower. Gemma3:4b is faster and practical for the 10-case baseline.

### What is the current best result?

Gemma3:4b: 10 cases, 50 fields, F1 0.920.  
Qwen3-VL:8b: 3 cases, 15 fields, F1 1.000.

### What is still incomplete?

The next step is to expand from 5 page-1 fields to more fields from page 2 and page 5, then compare extraction accuracy before and after improving handwriting realism.

## Very Short Summary To Say At The End

The project is now in a stronger thesis direction because I can generate synthetic clinical forms, store the correct values in FHIR, map them to PDF positions, extract them with visual language models, and benchmark the extraction result. This gives me a measurable research pipeline instead of only a visual form generator.

