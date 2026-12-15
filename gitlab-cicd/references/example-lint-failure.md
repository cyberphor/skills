# Investigate a lint failure

The user links pipeline 231 for a project and asks what failed. Use the project checkout to locate the failed lint job and inspect its log for that pipeline. The first actionable error is a formatter difference in `src/settings.py` and subsequent messages only report the nonzero exit.

Summarize the result as “Pipeline 231 failed in lint because the formatter would change `src/settings.py`.” Include the pipeline and job links. Name the formatter command from the job log as the local check a maintainer can run.
