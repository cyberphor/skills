# Search Latency Metric

## Intent

Monitor production search response performance.

## Definition

* Unit: milliseconds
* Population: Successful production search requests received by the gateway
* Formula: The nearest-rank 95th percentile of request latency values in the reporting window
* Reporting period: Each week from Monday 00:00 UTC inclusive to the next Monday 00:00 UTC exclusive
* Data source: Production search gateway logs, using request ID, receipt time, environment, type, outcome, and latency
* Classification: MOP
* KPI: No. Use as an operational performance metric unless the developer selects it to guide a key decision
* Exclusions: Failed requests and non-production traffic
* Limitations: The percentile describes observed successful requests. Record missing logs and low request counts.

## Open questions

* What latency standard should apply?
* Should the metric be segmented by query type or region?
