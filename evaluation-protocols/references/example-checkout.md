# Checkout Completion Evaluation Protocol

* Decision: determine whether production checkout completion meets its agreed standard
* Period: Monday 00:00 through the following Monday 00:00 UTC, end exclusive, based on checkout start time
* Evidence: checkout ledger with checkout ID, environment, start time, and payment time
* Eligible records: distinct production checkout IDs started during the period
* Exclusions: non-production records. Combine events for each checkout ID and count each start once
* Calculation: divide eligible IDs paid within 24 hours (including exactly 24 hours) by all eligible IDs, then multiply by 100
* Validation: require complete ledger coverage through 24 hours after the period ends. Reject conflicting starts or payments before start time
* Judgment: pass when the unrounded percentage is at least 90%, fail when it is lower, and insufficient evidence when the denominator is zero or source validation fails

In this example, the service owner approved protocol v1 and the [standard](../../success-standards/references/example-checkout.md) effective 2 March 2026.
