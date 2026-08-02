# Prompt D: Extraction With Total Verification

Extract the visible clinical form values into JSON.

Return JSON only with this structure:

```json
{
  "values": {},
  "checks": {}
}
```

Rules:

- Use canonical FHIR-style paths for `values`.
- For score tables, extract item-level values and total values.
- In `checks`, report whether totals match item values when enough values are visible.
- Do not invent missing values.
- Do not include explanation outside JSON.

Example:

```json
{
  "values": {
    "page-4.4.1": 1,
    "page-4.4.2": 0,
    "page-4.part-iv-total": 3
  },
  "checks": {
    "page-4.part-iv-total": "insufficient visible item values"
  }
}
```
