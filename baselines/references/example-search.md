# Search latency baseline

* Metric: weekly nearest-rank p95 latency in milliseconds for successful production searches
* Source: gateway logs
* Observation period: four complete weeks, 2026-05-04 through 2026-05-31 UTC
* Method: calculate each week's p95, then report the median of the four weekly p95 values
* Reference value: 420 ms
* Sample size: weekly p95 values of 400, 410, 600, and 430 ms from 950, 980, 1,120, and 960 requests respectively
* Conditions: normal production traffic with no planned load test
* Limitations: week three included a traffic spike. Without that week the median falls to 410 ms
* Interpretation: observed reference for comparison
