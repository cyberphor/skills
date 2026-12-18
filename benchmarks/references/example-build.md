# Build duration benchmark

* Question: how does current build duration compare with recent operation?
* Reference: [baseline](../../baselines/references/example-build.md) from 2026-05-04 through 2026-05-31 UTC
* Value: 8.6 minutes, the median of four weekly medians for successful main branch builds
* Metric match: CI logs, successful main branch builds, finish week, minutes
* Suitability: same runner pool and build definition are needed for a fair comparison
* Conditions: standard CI runner pool, capacity changed in week four
* Limitation: capacity change may affect comparability with current results
* Decision: reject the pooled reference for the expanded runner pool. Collect four full weeks at the new capacity
