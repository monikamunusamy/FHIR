# FHIR Mapping Editor Concept

Goal: build a small editor for designing and checking the mapping between the FHIR QuestionnaireResponse and the PDF output generator.

Current pipeline:

1. Rust generates synthetic case values.
2. Rust renders those values into the PDF forms.
3. Rust converts the same values into FHIR QuestionnaireResponse JSON.
4. Rust validates that the generated PDF, manifest, and FHIR values remain consistent.

Proposed editor:

- Show the FHIR linkId, for example `page-2.page-2-summary.bdi-ii`.
- Show the source data field, for example `page2_summary.bdi_ii`.
- Show the PDF target position, for example page number, x/y coordinate, width, and font size.
- Allow editing the mapping in one place instead of changing hard-coded coordinates in the Rust renderer.
- Export a mapping JSON file that the PDF generator and FHIR generator can both use.
- Add a preview mode so we can immediately see whether a field is placed correctly on the clinical form.

Why this is useful:

- It makes the pipeline easier to explain and maintain.
- It separates clinical/FHIR structure from visual PDF coordinates.
- It reduces manual coordinate mistakes.
- It helps validate that every PDF field has a matching FHIR field.

Implementation idea:

- Start with a JSON mapping file.
- Use the local web editor to adjust positions visually.
- The editor can display the scanned form page and let the user click/adjust field positions.
- The saved mapping can then drive both PDF rendering and FHIR consistency validation.
