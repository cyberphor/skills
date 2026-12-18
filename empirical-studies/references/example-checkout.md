# Checkout form experiment

Does a shorter form increase the share of checkouts paid within 24 hours?
The team predicts an increase of at least five percentage points.

Use all 400 participants available for a pilot. Randomly assign 200 to each form.
Keep prices and payment options fixed. Allow one checkout per participant.
Wait 24 hours after the last start. Compare independent proportions with an approximate 95% confidence interval.

| Synthetic ledger | Starts | Paid | Completion |
| --- | ---: | ---: | ---: |
| Original | 200 | 160 | 80% |
| Short | 200 | 172 | 86% |

All participants completed follow-up. The observed increase was six percentage points.

```text
Standard error = sqrt(0.80 × 0.20 / 200 + 0.86 × 0.14 / 200) ≈ 0.0374
95% interval = 0.06 ± 1.96 × 0.0374 ≈ [−0.013, 0.133]
```

The interval spans a decrease of 1.3 points to an increase of 13.3 points.
The pilot leaves both no improvement and a five-point improvement plausible.
