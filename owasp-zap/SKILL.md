---
name: owasp-zap
description: Reviews existing OWASP ZAP scan findings and prioritizes remediation using affected assets and impact. Use when asked to triage supplied ZAP output.
compatibility: Requires an existing ZAP report or alert export. Use captured request and response evidence when supplied.
metadata:
  author: Victor Fernandez III
---

# How to Triage OWASP ZAP Findings

1. Record the alert reference or rule ID, URL, method, parameter, risk, and confidence. Group duplicates while retaining affected instances. [ZAP alert fields](https://www.zaproxy.org/docs/desktop/start/features/alerts/).
2. Check the alert against captured evidence and application context. Set priority using impact, exposure, and evidence strength.
3. Record a disposition and a fix or evidence needed. Keep verification pending until existing evidence confirms the fix.

**Examples**

* A captured public response exposes a stack trace. Confirm information disclosure and recommend a generic error response.
* An alert on an admin route lacks response evidence. Keep it open and request the captured response and scan context.
* Two records report the same rule and affected input. Group them and retain both evidence records.
