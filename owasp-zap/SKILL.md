---
name: owasp-zap
description: Reviews existing OWASP ZAP scan findings and prioritizes remediation using affected assets and impact. Use when asked to triage supplied ZAP output.
compatibility: Requires an existing ZAP report or alert export. Use captured request and response evidence when supplied.
metadata:
  author: Victor Fernandez III
---

1. Record the alert reference or rule ID, URL, method, parameter, risk, and confidence. Group duplicates while retaining affected instances. [ZAP alert fields](https://www.zaproxy.org/docs/desktop/start/features/alerts/).
2. Check the alert against captured evidence and application context. Set priority using impact, exposure, and evidence strength.
3. Record a disposition and a fix or evidence needed. Keep verification pending until existing evidence confirms the fix.

**Examples**

* [Public Stack Trace](references/example-public-stack-trace.md)
* [Missing Response Evidence](references/example-missing-response-evidence.md)
* [Duplicate Alerts](references/example-duplicate-alerts.md)
