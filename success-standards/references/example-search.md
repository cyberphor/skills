# Search latency at the limit

In this example, the developer reserves 250 ms of the response budget for the search service.

* **Metric** — Weekly 95th percentile of successful production search durations from gateway logs, using the nearest rank
* **Rule** — Accept when p95 ≤ 250 ms for the week starting Monday at 00:00 UTC
* **Boundary cases** — 249 ms and 250 ms pass. 251 ms fails
* **Agreement** — The developer approved the inclusive limit in decision S1 for weeks starting on or after 2 March 2026
