# Search Latency Evaluation Report

* Period: 2026-12-07 00:00 to 2026-12-14 00:00 UTC
* Protocol: [search latency protocol v1](../../evaluation-protocols/references/example-search.md)
* Source: gateway logs, production search requests
* Evidence: 20 valid requests after excluding two failed requests and one health check
* Validation: complete coverage, unique IDs, and valid timings. The three largest observations were 235, 240, and 285 ms
* Calculation: nearest-rank p95 rank is `ceil(0.95 × 20) = 19`. The 19th sorted latency is 240 ms
* Standard: p95 latency at most 250 ms
* Judgment: **PASS**, because 240 ms is at most 250 ms

No protocol deviations were recorded.
