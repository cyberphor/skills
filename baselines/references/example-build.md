# Build duration baseline

* Metric: weekly median duration in minutes of successful main branch CI builds finished in the week
* Source: CI logs
* Observation period: four complete weeks, 2026-05-04 through 2026-05-31 UTC
* Method: calculate each week's median, then report the median of the four weekly medians
* Reference value: 8.6 minutes
* Sample size: weekly medians of 8.4, 8.5, 8.7, and 9.0 minutes from 40, 42, 38, and 44 builds respectively
* Conditions: main branch builds on the standard CI runner pool
* Limitations: runner pool capacity changed in week four
* Interpretation: observed reference for comparison
