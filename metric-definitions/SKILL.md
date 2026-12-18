---
name: metric-definitions
description: Defines metrics for measuring system outcomes and performance. Use when asked to define a metric, classify it, or identify a KPI.
metadata:
  author: Victor Fernandez III
---

# Metric Definitions

A metric definition states exactly what is measured, how it is calculated, and which evidence supports it.

* Identify the decision or outcome the metric must inform
* Define the measured quantity and unit
* Define the population and eligibility rules
* Define the calculation, including aggregation and rounding
* Set the reporting period and its time zone
* Identify the authoritative data source and required fields
* Classify the metric as a measure of performance (MOP) or measure of effectiveness (MOE)
* Identify whether the metric is a key performance indicator (KPI) and why
* Document exclusions, limitations, and unresolved questions
* Review the definition with the developer

A MOP measures a system's output or performance. A MOE measures how well an outcome meets its intended purpose. A KPI is a metric selected to guide attention or decisions. Classification and KPI status depend on the system's agreed outcomes and decisions.

## Output

Record each metric with its name, intent, unit, population, formula, reporting period, data source, classification, KPI status, exclusions, and limitations.

Use a consistent reporting window. For weekly metrics in these examples, use Monday 00:00 UTC inclusive through the next Monday 00:00 UTC exclusive.

## Examples

* [Search latency](references/example-search.md)
* [Checkout completion](references/example-checkout.md)
* [Main branch build duration](references/example-build.md)
