---
name: grype
description: Reviews existing Grype vulnerability findings and prioritizes remediation. Use when asked to triage Grype scan output against affected artifacts and asset impact.
compatibility: Requires an existing Grype report. Use the exact artifact identity when available.
metadata:
  author: Victor Fernandez III
---

1. Confirm the scan date, database version, and artifact digest or version when available.
2. Record the advisory ID, package ecosystem, name, installed version, location, match type, severity, and fix state. [Understanding Grype results](https://oss.anchore.com/docs/guides/vulnerability/interpreting-results/).
3. Verify the match against the advisory and package ecosystem. Check broad CPE matches and distro-specific backports.
4. Prioritize by exposure and impact. Record the evidence and recommend an available fix or a next step.

**Examples**

* [Exposed Image with an Available Fix](references/example-exposed-image-with-fix.md)
* [Isolated Build Image without a Fix](references/example-isolated-build-image-without-fix.md)
* [Uncertain CPE Match](references/example-uncertain-cpe-match.md)
