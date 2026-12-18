# Checkout completion benchmark

* Question: how does current checkout completion compare with recent operation?
* Reference: [baseline](../../baselines/references/example-checkout.md) from 2026-05-04 through 2026-05-31 UTC
* Value: 68.4% of 12,480 distinct checkout IDs started in those weeks were paid within 24 hours
* Metric match: production checkout ledger, distinct IDs, UTC start week, 24-hour payment window
* Suitability: same eligibility rules and calculation method as the metric being compared
* Conditions: four complete weeks, queried seven days after close for late ledger events
* Limitation: the value may change if events arrive after the query
* Decision: use the pooled rate for another four-week cohort with the same payment window and seven-day reporting delay
