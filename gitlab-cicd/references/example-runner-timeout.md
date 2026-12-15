# Identify a runner timeout

Pipeline 118 times out before its test job starts. Read the failed job's time range and trace in GitLab. The last message is a runner setup timeout, and the trace contains no test invocation.

Report that pipeline 118 has no test results because the runner timed out during setup. Link the job and cite the last setup message. Check an adjacent successful pipeline for its setup duration if the comparison helps a maintainer distinguish a runner problem from a test regression.
