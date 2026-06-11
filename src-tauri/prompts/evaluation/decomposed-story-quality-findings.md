# Decomposed Story Quality Finding Extraction

Extract quality findings from section scores.

Return only grounded findings. Every finding must include:
- severity: High, Warning, or Info
- rubric dimension
- document id
- location hint
- message
- suggested improvement

Merge near-identical findings within the same section.
