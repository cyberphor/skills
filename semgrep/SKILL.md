---
name: semgrep
description: Reviews existing Semgrep findings against source code and asset context. Use when asked to triage Semgrep scan output and prioritize remediation.
compatibility: Requires an existing Semgrep report. Use the scanned source revision and rule definitions when available.
metadata:
  author: Victor Fernandez III
---

# How to Triage Semgrep Findings

1. Confirm the scanned revision and record the rule ID, file, and line for each finding.
2. Review the rule and matched code. Trace relevant data flow and check safeguards at that revision. [Semgrep rule documentation](https://docs.semgrep.dev/writing-rules/overview).
3. For dependency findings, check the version and reported reachability. For secret findings, record the reported validation status and redact values.
4. Prioritize by production reachability and impact. Record a disposition, evidence, and a fix or evidence needed. [Semgrep triage reasons](https://semgrep.dev/products/product-updates/new-triage-reason-workflows-filter-by-triage-reason-in-platform/).

**Examples**

* Request data enters SQL text. Confirm the finding and recommend a parameterized query.
* A match appears only in an unshipped fixture. Document the production scope.
* The report references a sanitizer absent from the supplied code. Keep the finding open pending source review.
