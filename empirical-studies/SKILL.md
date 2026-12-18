---
name: empirical-studies
description: Designs and conducts trials to test hypotheses. Use when asked to plan an empirical study, run an experiment, or analyze results and uncertainty.
metadata:
  author: Victor Fernandez III
---

# Empirical Studies

## Design the study

1. State the research question. Identify the population, intervention, comparison, and outcome.
2. Write a testable hypothesis. Specify the effect that would matter and the observations that would contradict the prediction.
3. Choose a [metric](../metric-definitions/SKILL.md) and an experimental unit. Identify the independent variable and potential confounders.
4. Define the control condition. Hold other variables constant, block by comparable conditions, or randomize assignment.
5. Specify the sample size and its rationale, stopping rule, exclusions, effect calculation, and uncertainty method before collecting results.
6. Check that the available environment and permissions support the trials. If blocked, provide the study plan and identify missing inputs.

## Conduct trials and report findings

1. Run the planned trials. Record each assignment, configuration, version, observation, and deviation.
2. Check evidence quality and coverage. Retain excluded observations with reasons.
3. Calculate the effect against the control. Account for pairing or repeated observations of the same unit.
4. Quantify uncertainty. State the method, assumptions, and limits of inference.
5. Report the question, hypothesis, design, evidence location, trial counts, results, and limitations.
6. Explain what the evidence supports. Identify confounders and open questions. Distinguish causal findings from associations.

Label simulated data explicitly. Never report planned trials as completed.

## Examples

These small synthetic studies illustrate the calculations. Their trial counts are specific to each example.

* [Search index replay](references/example-search.md)
* [Checkout form experiment](references/example-checkout.md)
* [Build cache pilot](references/example-build.md)
