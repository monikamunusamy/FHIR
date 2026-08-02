# Model Comparison Summary

## Current Results

| Model | Cases | Fields | Correct | F1 | Notes |
|---|---:|---:|---:|---:|---|
| gemma3:4b | 10 | 50 | 46 | 0.920 | Practical local baseline; OP date was the weakest field |
| qwen3-vl:8b | 1 | 5 | 5 | 1.000 | First quality check |
| qwen3-vl:8b | 3 | 15 | 15 | 1.000 | More accurate, but slower locally |
| gemma3:4b | 3 | 44 truth / 45 predicted | 27 | 0.607 | Expanded 15-field test; page-2 fields are harder |
| gemma3:4b old style | 3 | 15 | 15 | 1.000 | First realism comparison on easier page-1 fields |
| gemma3:4b current style | 3 | 15 | 15 | 1.000 | Realism changes did not hurt easier page-1 extraction |

## Interpretation

Gemma3:4b is faster and practical for repeated local 10-case runs. Qwen3-VL:8b appears stronger for field extraction, but it is slower on the Mac, so it should be scaled carefully.

The expanded 15-field Gemma test shows that page-2 fields are currently much harder than page-1 header fields. This gives a clear next implementation target: improve crops and prompts for stimulation parameters and summary score fields.

## Thesis Use

This model comparison supports the thesis because it shows that the generated forms are now part of a measurable evaluation loop. The same FHIR ground truth and field mappings are used across models, making the comparison repeatable.
