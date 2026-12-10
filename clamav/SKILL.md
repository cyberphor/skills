---
name: clamav
description: Triages ClamAV detections and scan errors. Use when asked to review an existing ClamAV scan report or log.
compatibility: Requires scan output. Use scan settings, signature database details, and file metadata when available.
metadata:
  author: Victor Fernandez III
---

# How to Triage ClamAV Results

1. Check the scan scope, signature database age, and errors. Record skipped or unreadable files as coverage gaps. For `clamscan`, exit codes `0`, `1`, and `2` mean no detection, detection, and error respectively. [ClamScan manual](https://github.com/Cisco-Talos/clamav/blob/main/docs/man/clamscan.1.in#L343-L349).
2. Record each `FOUND` result with its path, signature, and SHA-256 if available. Check file provenance, signature type, and existing endpoint evidence. [Interpreting scan alerts](https://github.com/Cisco-Talos/clamav-documentation/blob/main/src/faq/faq-scan-alerts.md).
3. Give each alert a disposition, supporting evidence, and next action. Escalate corroborated malware for containment. Flag suspected false positives for review.

**Examples**

* A known EICAR fixture is an expected test detection.
* A permission error on an archive leaves a coverage gap.
* A hash confirmed as malicious warrants escalation for containment.
