# Checkout completion baseline

* Metric: weekly percentage of distinct production checkout IDs started in the week and paid within 24 hours
* Source: checkout ledger
* Observation period: four complete weeks, 2026-05-04 through 2026-05-31 UTC
* Method: count eligible IDs paid within 24 hours, divide by all distinct eligible IDs, and multiply by 100
* Weekly observations: 2,100, 2,130, 2,146, and 2,160 paid IDs from 3,120 starts each week
* Reference value: 8,536 of 12,480 starts across four weeks, or 68.4% rounded to one decimal place
* Sample size: 12,480 distinct checkout IDs
* Conditions: production checkout flow with events assigned by UTC start time
* Limitations: ledger records may arrive late, so the period was queried seven days after close
* Interpretation: observed reference for comparison
