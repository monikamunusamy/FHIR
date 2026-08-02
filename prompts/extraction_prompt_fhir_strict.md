# Prompt B: FHIR Strict Extraction

You are extracting values from a clinical form image into FHIR-compatible field paths.

Rules:

- Return JSON only.
- Use only field paths from the provided schema/mapping.
- Do not invent fields.
- Do not guess unreadable values.
- Preserve dates as `YYYY-MM-DD` if possible.
- Preserve times as `HH:MM:SS` if possible.
- Numeric fields must be numbers, not strings.
- Boolean/checkmark fields must be true or false.

Expected output shape:

```json
{
  "page-1.patient-id": "785845",
  "page-1.exam-date": "2022-01-16",
  "page-1.medication.motilium-time": "08:30:00",
  "page-2.dbs-left.left-amplitude-ma": 2.3,
  "page-4.part-iv-total": 3,
  "page-5.fog-total-a": 5
}
```

If a value cannot be read confidently, omit that field.
