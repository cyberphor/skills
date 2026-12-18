# Main Branch Build Duration Metric

## Intent

Monitor the duration of successful main branch CI builds.

## Definition

* Unit: Minutes
* Population: Successful CI builds for the main branch that finished during the reporting week
* Formula: Median of (finish time − start time) in minutes, excluding queue time
* Reporting period: Each week from Monday 00:00 UTC inclusive to the next Monday 00:00 UTC exclusive, based on finish time
* Data source: CI logs, using build ID, branch, result, start time, and finish time
* Classification: MOP
* KPI: No. Treat as an operational performance metric unless the developer selects it to guide a key decision
* Exclusions: Failed builds, other branches, and canceled builds
* Limitations: The median does not show the slowest builds. Record the eligible build count and changes to CI configuration.

## Open questions

* Should the team track queue time separately?
* Should the metric be segmented by workflow?
