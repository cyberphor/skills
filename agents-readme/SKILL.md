---
name: agents-readme
description: Creates, reviews, or updates AGENTS.md files. Use when you encounter or are asked to create, updated, or review AGENTS.md files. 
compatibility: Requires repository read access and write access to create or update AGENTS.md. Building agents-readme-factory requires Cargo, make, and Rust 1.89 or later.
metadata:
  author: Victor Fernandez III
---

## Creating

1. Check if `agents-readme-factory` is installed. If it is unavailable, run `make` in the skill's [scripts/agents-readme-factory](scripts/agents-readme-factory/Makefile) directory
2. Use `agents-readme-factory` to create the new `AGENTS.md`

**Using `agents-readme-factory`**  
* `agents-readme-factory` writes to the current directory by default (use `--output-dir DIRECTORY` to specify another existing directory)
* Pass the purpose using `--purpose` 
* Pass the desired outcome using `--desired-outcome`
* Supply at least one capability and one metric
* Repeat `--capability` for each capability
* Start each eval row with `--metric` and supply `--eval`, `--unit`, `--measurement`, `--comparison`, and `--standard` for that row
* Use `count` for nonnegative whole numbers or `percent` for values from 0 to 100 without a `%` suffix
* Use `at-least`, `at-most`, or `exactly` for `--comparison`
* `agents-readme-factory` includes the standard in the Eval cell and compares it with the measurement to determine `PASS` or `FAIL`. 

Below is one example of using `agents-readme-factory`.

```sh
agents-readme-factory \
  --purpose 'Reduce the time staff spend coordinating shared equipment.' \
  --desired-outcome 'Staff can reserve equipment without asking a coordinator to check availability.' \
  --capability 'Show equipment availability for a requested time slot' \
  --capability 'Confirm a reservation only when the equipment is still available' \
  --metric 'Valid reservation completion rate' \
    --eval 'Run the booking fixtures, divide confirmed valid requests by all valid requests, and multiply by 100' \
    --unit percent --measurement 99 --comparison at-least --standard 98 \
  --metric 'Overlapping reservations' \
    --eval 'Submit concurrent requests for the same equipment and time slot, then count confirmed reservation pairs that overlap' \
    --unit count --measurement 0 --comparison exactly --standard 0
```

The command above will produce an `AGENTS.md` file with the following content. 

```md
## Purpose

Reduce the time staff spend coordinating shared equipment.

## Desired Outcome

Staff can reserve equipment without asking a coordinator to check availability.

## Capabilities

* Show equipment availability for a requested time slot
* Confirm a reservation only when the equipment is still available

## Standards of Success

| Metric | Eval | Measurement | Judgment |
| --- | --- | --- | --- |
| Valid reservation completion rate | Run the booking fixtures, divide confirmed valid requests by all valid requests, and multiply by 100 (standard: at least 98%) | 99% | `PASS` |
| Overlapping reservations | Submit concurrent requests for the same equipment and time slot, then count confirmed reservation pairs that overlap (standard: exactly 0) | 0 | `PASS` |
```

## Reviewing

* If there isn't an `AGENTS.md` file within the project, ask the user if they want you to make one
* If the `AGENTS.md` doesn't satisfy the criteria below, flag what is missing and offer addressing what needs to be changed. Do not modify the `AGENTS.md` file unless told to do so. 
* Purpose: does it explain why the project exists?
* Desired Outcomes: does it describe what should change because the project exists?
* Capabilities: does it identify what the project must be able to do to achieve the desired outcomes?
* Standards of Success: does it use a table with Metric, Eval, Measurement, and Judgment columns, with the success value in each Eval cell?
  * Metrics: does it identify what is measured and how it is calculated?
  * Evals: does it describe the procedure being used to assess a capability or desired outcome?
  * Measurements: does it identify the result that will be observed by an eval?
  * Standard: does it identify the value required for success?
  * Judgment: does it record the decision obtained by comparing the measurement with the standard?

## AGENT.md Examples

* [Equipment reservation app](references/example-app.md)
* [Collection of Terraform modules](references/example-terraform-modules.md)
* [Custom evaluation harness](references/example-custom-harness.md)
