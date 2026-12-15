---
name: loki
description: Queries Grafana Loki logs with LogQL. Use when asked to search logs or triage an incident in Loki.
compatibility: Requires read access to the relevant Loki data source through Grafana Explore or LogCLI.
metadata:
  author: Victor Fernandez III
---

1. Set the incident time range and identify available service, environment, or namespace labels.
2. Start with a narrow stream selector. Add literal line filters before parsers to reduce query work. [Log queries](https://grafana.com/docs/loki/latest/query/log_queries/).
3. Use a parser that matches the log format, such as `json` or `logfmt`. Check `__error__` when filtering parsed fields.
4. Compare results with a baseline window. If results are empty, check label values, retention, and ingestion. Record the data source, time range, query, evidence, and gaps.

**Examples**

* [Find Production Checkout Errors](references/example-production-checkout-errors.md)
* [Find Checkout Server Errors](references/example-checkout-server-errors.md)
* [Count Checkout Errors](references/example-checkout-error-count.md)
