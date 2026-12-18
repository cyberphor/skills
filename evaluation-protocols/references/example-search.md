# Search Latency Evaluation Protocol

* Decision: determine whether production search latency meets its agreed standard
* Period: Monday 00:00 through the following Monday 00:00 UTC, end exclusive
* Evidence: gateway logs containing request ID, receipt timestamp, environment, request type, status, and latency in milliseconds
* Eligible records: successful production search requests in the period
* Exclusions: non-production requests, failed requests, and health checks
* Validation: check coverage and unique request IDs. Require valid timestamps and nonnegative latency for every eligible request
* Calculation: sort eligible latency values in ascending order and select rank `ceil(0.95 × n)` for nearest-rank p95
* Judgment: pass when unrounded p95 is at most 250 ms, fail when it is greater, and insufficient evidence when validation fails or no valid records remain

In this example, the service owner approved protocol v1 and the [standard](../../success-standards/references/example-search.md) effective 2 March 2026.
