# AGENTS.md

## Purpose

Reduce the time contributors spend reproducing and diagnosing regressions.

## Desired Outcome

Contributors can reproduce test results and identify regressions in candidate builds before merging changes.

## Capabilities

* Run deterministic test scenarios against a selected build
* Capture scenario inputs, outputs, and environment details
* Compare observed results with versioned expected results
* Report failures with enough context to reproduce them

## Standards of Success

| Metric | Eval | Measurement | Judgment |
| --- | --- | --- | --- |
| Scenario pass rate | Run the pinned regression suite and divide passing scenarios by total scenarios, then multiply by 100 (standard: at least 95%) | 97.5% | `PASS` |
| Result reproducibility | Repeat each pinned scenario in three clean runs and divide scenarios with identical outcomes by total scenarios, then multiply by 100 (standard: exactly 100%) | 100% | `PASS` |
| Failure context completeness | Inspect failed scenario reports and divide reports containing inputs, build identifier, and environment details by total failed reports, then multiply by 100 (standard: at least 98%) | 94% | `FAIL` |
