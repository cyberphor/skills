# Search latency benchmark

* Question: how does current production search latency compare with recent operation?
* Reference: [baseline](../../baselines/references/example-search.md) from 2026-05-04 through 2026-05-31 UTC
* Value: 420 ms, the median of four weekly nearest-rank p95 values
* Metric match: successful production searches, gateway logs, milliseconds, weekly periods
* Suitability: same production population and calculation method as the metric being compared
* Conditions: normal production traffic, one traffic anomaly remains in the reference
* Limitation: the anomaly may make this reference less representative
* Decision: use 420 ms for four-week comparisons that include traffic spikes. Use the same median of weekly p95 values
