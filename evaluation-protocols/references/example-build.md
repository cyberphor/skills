# Build Duration Evaluation Protocol

* Decision: determine whether main branch CI build duration meets its agreed standard
* Period: Monday 00:00 through the following Monday 00:00 UTC, end exclusive, based on build finish time
* Evidence: CI logs with build ID, branch, status, start time, and finish time
* Eligible records: successful builds on the main branch finished during the period
* Exclusions: other branches and unsuccessful builds
* Calculation: compute duration from start to finish in minutes, sort values, and take the median. For an even count, average the two middle values
* Validation: check coverage and unique build IDs. Require both timestamps and a positive duration for every eligible build
* Judgment: pass when the unrounded median is at most 10 minutes, fail when it is greater, and insufficient evidence when validation fails or no eligible builds remain

In this example, the service owner approved protocol v1 and the [standard](../../success-standards/references/example-build.md) effective 2 March 2026.
