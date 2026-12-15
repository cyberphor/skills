# Trace a failed job's missing input artifact

The downstream report job in pipeline 56 says `results.xml` is missing. Read its trace and the upstream test job's artifact-upload result. The test job wrote `reports/results.xml` and the report job looked for `results.xml` at the workspace root.

State the two paths, link both jobs, and report that the artifact path mismatch explains the report failure. Identify the CI configuration file where a maintainer can align the paths.
