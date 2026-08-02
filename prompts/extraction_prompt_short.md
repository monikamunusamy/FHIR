# Prompt A: Short Extraction

You are given an image of a clinical Parkinson assessment form.

Extract all visible filled values from the form.

Return only valid JSON. Do not include explanation.

Use field paths as keys where possible:

```json
{
  "page-1.patient-id": "",
  "page-1.exam-date": "",
  "page-2.dbs-system": "",
  "page-4.part-iv-total": "",
  "page-5.fog-total-a": ""
}
```

If a field is not visible, omit it.
