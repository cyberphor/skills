---
name: security-findings
description: Reviews and responds to security findings. Use when asked to review and/or respond to the output of security tools that perform malware detection, credential detection, Static Application Security Testing (SAST), Software Composition Analysis (SCA), or Dynamic Application Security Testing (DAST).
compatibility: Requires cargo, make, and rustc to install watson from source.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

Check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.

* `cargo`
* `make`
* `rustc`

## Setup

1. If `watson` not installed, run `make` in the skill's [scripts/watson](./scripts/watson/Makefile) directory
2. Review the [glossary](references/GLOSSARY.md) to align responses and actions with the user's semantic understanding of security findings

## Part 1: Triage

1. Sort and review findings by [tool category](references/GLOSSARY.md#tool-category), [rule category](references/GLOSSARY.md#rule-category), and [vulnerability source](references/GLOSSARY.md#vulnerability-source)
2. Categorize each finding as a true positive or false positive
  * Findings that are true positives match their rule criteria
  * Findings that are false positives do not match their rule criteria
  * Use both the tool name and rule ID to search for the rule criteria
3. For each true positive, run `watson triage --tool <tool> --rule <rule-id> --location <location> --verdict true-positive` to create a file in `investigate/`
4. For each false positive, run `watson triage --tool <tool> --rule <rule-id> --location <location> --verdict false-positive` to create a file in `tune/`
  * Write the location as `path:line` for code findings, `package@version` for SCA findings, and the full URL for DAST findings so that the same finding always gets the same file name
  * If watson reports that the finding already exists, do not create a duplicate

## Part 2: Investigate

1. Read each finding in `investigate/`
2. Determine the scope of the finding
  * Identify the source of the vulnerability
  * Search the rest of the source code for other occurrences of the same pattern
3. Determine whether the finding is reachable and exploitable in this environment, in this order
  * For malware findings, check whether the artifact was executed or deployed
  * For credential findings, check whether the credential is valid and what it can access
  * For SCA findings (e.g., findings from dependency scanners), check whether the vulnerable function is called. For dependency and container scan findings, inspect every finding from the failing run alongside the repository's OpenVEX statements. Compare each statement's product versions with the package versions in the scan output or SBOM, and identify statements that no longer match
  * For SAST findings, trace whether untrusted input reaches the flagged code
  * For DAST findings, confirm the endpoint is exposed to would-be attackers
4. Run `watson document <file> --scope <text> --evidence <text>` to document the scope and the evidence from steps 2 and 3

## Part 3: Respond

1. For each finding in `investigate/`, choose a risk response based on the evidence in its file
  * Accept: the finding is not reachable or exploitable in this environment, or its impact is tolerable. For an OpenVEX `not_affected` statement, use this response only when the available evidence supports its justification. The next action is a security advisory explaining why it is not a problem.
  * Transfer: a control managed by a third party already addresses the finding. The next action is a security advisory naming the third party and the control.
  * Reduce: the finding is a problem, but a patch or compensating control lowers the risk. For SCA findings, when a fixed version exists and repository constraints allow it, propose the upgrade and update any OpenVEX statements whose product versions no longer match the scanned package versions. The next action is that change.
  * Eliminate: the vulnerable package, code, or feature is not needed. The next action is removing it.
  * Name every unresolved finding and explain why in the diagnosis
2. Run `watson decide <file> --response <accept|transfer|reduce|eliminate> --action <text>` to record the response and the next action
  * watson refuses to record a response if the finding has no evidence
3. For each accept or transfer, write a security advisory in `advisories/`, named after the finding's file
  * If the finding is a known vulnerability with an identifier (ex: a CVE or GHSA ID) in a specific product or package, use the [OpenVEX](../openvex/SKILL.md) skill to write the advisory
    * For transfer, name the third party and the control in the document
  * Otherwise (ex: credential findings, malware findings, or SAST and DAST rule matches with no vulnerability identifier), write a markdown advisory named `<finding file name>.md`
    * For accept, explain with the evidence why the finding is not a problem
    * For transfer, name the third party and the control, and cite where the control is documented
  * The advisory is a draft for a person to review and sign
4. For each finding in `tune/`, determine the change that stops the false positive in the security tool's configuration
  * Prefer the narrowest change (ex: excluding the specific line or file) over disabling the rule
  * Record the proposed change using the [Architecture Decision Record](../adr/SKILL.md) skill
5. Find where each security tool is executed in the CI pipeline and where its configuration lives in the repository
6. Open one pull request per tool that contains every proposed change for that tool
  * Explain in the pull request why each finding is a false positive
