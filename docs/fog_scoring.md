# Freezing of Gait (Ziegler) generation

The generated page 5 follows the form's 12-task, four-condition structure.
Each task is scored from 0 to 3:

- `0`: no festination and no freezing; rendered as a handwritten `O`
- `1`: festination/shuffling while the patient continues
- `2`: freezing that the patient overcomes independently
- `3`: task abortion or external help/cue required

The total for each condition is the sum of its 12 task scores, with a maximum
of 36.

## Conditions

| Column | Stimulation | Medication |
|---|---|---|
| a | ON | OFF |
| b | ON | ON |
| c | OFF | OFF |
| d | OFF | ON |

## Synthetic generation model

`generate_fog_scores()` in
`src/bin/generate_id_date_batch_rust.rs` creates one correlated case-level
severity and then generates the 12 tasks. The second and third task blocks
increase task demand, while turns and the narrow doorway can increase the
score.

The current synthetic model uses conservative non-worsening treatment
constraints:

- `b <= a`: medication ON does not worsen stimulation-ON score
- `d <= c`: medication ON does not worsen stimulation-OFF score
- `a <= c`: stimulation ON does not worsen medication-OFF score
- `b <= d`: stimulation ON does not worsen medication-ON score

These inequalities are engineering assumptions for internally consistent
synthetic records. They are not a claim that every real patient responds
monotonically, and they require clinical review before the generated
distribution can be described as clinically validated.

## Representation and validation

- `generate_id_date_batch.py` renders `O` for score 0 and the numeric score for
  1-3.
- `generate_fhir_responses.py` maps all 48 item scores and four totals to the
  FHIR `QuestionnaireResponse`.
- `validate_generated_cases.py` recalculates totals, checks score/mark
  consistency and condition constraints, and compares every item across the
  manifest, PDF render audit, and FHIR response.

## Clinical source

The task structure and score meanings follow the Freezing of Gait assessment
course described by Ziegler et al.:

Ziegler K, Schroeteler F, Ceballos-Baumann AO, Fietzek UM. A new rating
instrument to assess festination and freezing gait in Parkinsonian patients.
Movement Disorders. 2010;25(8):1012-1018. DOI: 10.1002/mds.22993.
