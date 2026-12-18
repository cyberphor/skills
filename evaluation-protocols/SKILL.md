---
name: evaluation-protocols
description: Defines repeatable procedures for evaluating measured results against agreed standards. Use when asked to define evidence, calculations, exclusions, or judgment rules for an evaluation.
metadata:
  author: Victor Fernandez III
---

# Evaluation Protocols

An evaluation protocol states how to collect and assess evidence so another person can repeat the evaluation.

* Identify the decision the evaluation must support and the metric definitions and standards it uses
* Confirm the developer agrees with the evaluation scope and judgment rules
* Set the reporting period, timezone, and exact start and end boundaries
* Define eligible records, required evidence, and the authoritative data source
* Define exclusions, deduplication, missing-data handling, and validation checks
* Specify calculations, including percentile or median method and treatment of boundary values
* State comparison operators and outcomes for passing, failing, or insufficient evidence
* Record protocol version, owner, approval, and effective date
* Resolve ambiguity with the developer before finalizing the procedure

Keep the protocol independent of a single evaluation run. Link results to the protocol version used.

## Examples

* [Search latency](references/example-search.md)
* [Checkout completion](references/example-checkout.md)
* [Build duration](references/example-build.md)
