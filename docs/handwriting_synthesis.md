# Handwriting Synthesis

The form renderer uses a lightweight trajectory-sampling layer inspired by
Alex Graves' recurrent handwriting synthesis work. It is not a bundled copy
of the original neural-network model or its training data.

Rust generates one latent handwriting style per synthetic case. The style
contains:

- sampling temperature
- style bias
- trajectory correlation
- velocity smoothing
- pen-pressure variation
- baseline drift
- slant, scale, spacing, opacity, and stroke width

The Rust renderer applies that style consistently while rendering the case.
Numeric scores are drawn as sampled pen trajectories. Longer text uses the
selected handwriting font as a glyph scaffold, then receives character-level
variation and correlated word-level baseline drift.

Check marks are sampled pen trajectories rather than a fixed symbol. Each
writer profile keeps a recognizable check-mark habit, while curvature,
pressure, placement, and ink density vary slightly for every box.

Repeated numeric characters use a small set of writer-consistent stroke
alternatives, so repeated digits do not become identical stamps. Every page is
visibly labeled as synthetic research data and carries matching PDF metadata.

The handwritten ink layer also uses restrained effects inspired by Augraphy:
minor edge bleed, uneven ink density, occasional dry-pen gaps, and fine paper
absorption. These effects are deliberately not applied to the complete page,
so the original printed grid and clinical form remain clear.

This provides the useful behavior of the referenced model for this dataset:
consistent writing within a case, visible differences between writers,
smooth strokes, controlled randomness, and reproducible output from the Rust
seed.

References:

- Alex Graves, handwriting synthesis demonstration:
  https://www.cs.toronto.edu/~graves/handwriting.html
- Distill, Experiments in Handwriting with a Neural Network:
  https://distill.pub/2016/handwriting/
- Sparkfish, Augraphy paper and document augmentation pipeline:
  https://github.com/sparkfish/augraphy-paper
