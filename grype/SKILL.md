---
name: grype
description: Reviews existing Grype vulnerability findings and prioritizes remediation. Use when asked to triage Grype scan output against affected artifacts and asset impact.
compatibility: Requires an existing Grype report. Use the exact artifact identity when available.
metadata:
  author: Victor Fernandez III
---

# How to Triage Grype Findings

1. Confirm the scan date, database version, and artifact digest or version when available.
2. Record the advisory ID, package ecosystem, name, installed version, location, match type, severity, and fix state. [Understanding Grype results](https://oss.anchore.com/docs/guides/vulnerability/interpreting-results/).
3. Verify the match against the advisory and package ecosystem. Check broad CPE matches and distro-specific backports.
4. Prioritize by exposure and impact. Record the evidence and recommend an available fix or a next step.

**Examples**

* If a fix is available for an exposed production image, prioritize the upgrade and redeployment.
* If a finding in an isolated build image has no fix, track it and document exposure.
* If a CPE match has uncertain package identity, mark it unverified and request artifact evidence.
