# Search index replay

Does index B reduce nearest-rank p95 latency by at least 20 ms on average compared with index A?

Replay all four available traffic traces against both indexes on the same host and catalog snapshot.
Warm each index before replay. Randomize index order within each pair. Keep concurrency fixed.
Use each trace as one unit. Report the mean paired reduction and its observed range.

| Synthetic trace | A p95 (ms) | B p95 (ms) | A − B (ms) |
| --- | ---: | ---: | ---: |
| 1 | 260 | 230 | 30 |
| 2 | 240 | 230 | 10 |
| 3 | 270 | 245 | 25 |
| 4 | 250 | 235 | 15 |

All trials completed. The mean reduction reached 20 ms, but individual reductions ranged from 10 to 30 ms.
The range describes variation across these traces. Four selected traces cannot establish the effect across all production traffic.
