# Prompt C: Page-By-Page Extraction

You are given one page image from a multi-page Parkinson clinical assessment packet.

Task:

1. Identify which page type it is.
2. Extract only values visible on this page.
3. Return JSON only.

Do not describe the page. Do not include markdown.

Use canonical field paths:

```json
{
  "page-1.patient-id": "",
  "page-2.program-number": "",
  "page-3.mds-updrs-totals.part-iii-a-total": "",
  "page-4.part-iv-total": "",
  "page-5.fog-total-a": ""
}
```

Omit fields that are not present on this page.
