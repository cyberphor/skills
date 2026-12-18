# Checkout Completion Metric

## Intent

Measure whether production checkout attempts result in timely payment.

## Definition

* Unit: Percent
* Population: Distinct production checkout IDs started during the reporting week
* Formula: Number of eligible checkout IDs paid within 24 hours of start divided by the number of eligible checkout IDs, multiplied by 100
* Reporting period: Each week from Monday 00:00 UTC inclusive to the next Monday 00:00 UTC exclusive, based on checkout start time
* Data source: Checkout ledger, using checkout ID, environment, start time, and payment time
* Classification: MOE
* KPI: Yes, when the developer uses successful purchase completion as a key outcome
* Exclusions: Non-production checkouts and duplicate records for the same checkout ID
* Limitations: Checkouts started near the end of a reporting week need 24 hours to mature. Finalize the metric only after that window has elapsed.

## Open questions

* How should canceled checkouts be treated?
* How should missing or delayed payment events be handled?
