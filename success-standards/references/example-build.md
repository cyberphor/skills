# Clarifying the build duration limit

In this example, the developer asks for a typical build to finish “under ten minutes.”

* **Metric** — Median duration of successful main branch builds that finish in a Monday-to-Monday UTC week
* **Rationale** — Developers plan a ten-minute review break while the build runs
* **Proposal** — Accept when the weekly median is less than 10 minutes
* **Clarification** — Does a median of exactly 10 minutes leave enough time for the next review?
* **Decision** — The developer confirms that exactly 10 minutes is acceptable. Decision B1 adopts median ≤ 10 minutes for weeks starting on or after 2 March 2026
* **Boundary cases** — 9.99 and 10 minutes pass. 10.01 minutes fails
