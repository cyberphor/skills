---
name: success-standards
description: Defines acceptable results for a metric. Use when asked to set, review, or revise a success threshold or obtain developer agreement on a standard.
metadata:
  author: Victor Fernandez III
---

# Success Standards

1. Identify the outcome or capability that the developer wants to assess.
2. Select the [metric definition](../metric-definitions/SKILL.md) that measures it. Confirm the population, unit, calculation, and reporting period.
3. Ask the developer which results are acceptable and what happens if the system misses the target.
4. Check applicable requirements. Use [baselines](../baselines/SKILL.md) and [benchmarks](../benchmarks/SKILL.md) to explain feasibility. Confirm any proposed target separately.
5. Specify the comparison operator and threshold in the metric's unit. For a range, specify both bounds and their operators.
6. Test values below, at, and above each boundary. Compare unrounded values unless the developer specifies another rule.
7. If several conditions apply, specify which must hold together. Refer evidence gaps to the [evaluation protocol](../evaluation-protocols/SKILL.md).
8. Show the developer the exact rule, rationale, and boundary cases. Ask for explicit agreement before adopting the standard.
9. If agreement is pending, label the rule as proposed. Record unresolved questions. Keep any previously agreed standard in effect.

## Standard

Record the metric and scope, acceptance rule, rationale, boundary cases, and agreement status.
For an agreed rule, include the decision source and effective period.
Preserve previous versions so reviewers can reproduce earlier judgments.

## Examples

* [Search latency at the limit](references/example-search.md)
* [Checkout completion before rounding](references/example-checkout.md)
* [Clarifying the build duration limit](references/example-build.md)
