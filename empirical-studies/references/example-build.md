# Build cache pilot

Does a warm cache reduce median build duration by at least two minutes on the available release candidates?

Run each of the three candidate commits twice on identical isolated runners.
Randomize the order of cold and warm runs. Restore the same dependency snapshot before each warm run.
Keep compiler versions and test settings fixed. Compare medians and check sensitivity by dropping one pair at a time.

| Synthetic CI log | Cold (min) | Warm (min) |
| --- | ---: | ---: |
| A | 12 | 9 |
| B | 10 | 9 |
| C | 14 | 13 |

All six builds succeeded. The medians were 12 and 9 minutes, a three-minute reduction.
Omitting A, B, or C gives reductions of 1, 2, or 2 minutes respectively.
The conclusion depends on commit A. The pilot gives limited evidence about future commits.
