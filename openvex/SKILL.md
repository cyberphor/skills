---
name: openvex
description: Writes and reviews OpenVEX JSON-LD documents for specific software artifacts and vulnerabilities. Use when asked to create, update, or validate OpenVEX statements.
compatibility: Requires artifact and vulnerability evidence. Use an OpenVEX validator and the intended consumer when available.
metadata:
  author: Victor Fernandez III
---

# How to Write OpenVEX Documents

OpenVEX records a vulnerability's status for a specific product. Use the specification version that the intended consumer supports. [OpenVEX specification](https://github.com/openvex/spec/blob/main/OPENVEX-SPEC.md).

## Evidence and Status

Bind each statement to the exact artifact using a versioned package URL or image digest. Set `vulnerability.name` to the advisory identifier. Add known aliases and relevant `subcomponents` when they help the consumer match the finding.

Choose `status` from evidence for that artifact.

* Use `affected` when the vulnerability affects the product. Add an `action_statement` with remediation or mitigation.
* Use `fixed` when evidence confirms the exact artifact contains the fix.
* Use `not_affected` when evidence shows why the product is unaffected. Prefer a specification-defined `justification`. Supply an `impact_statement` if you omit `justification`.
* Use `under_investigation` when applicability remains unresolved.

Record supporting evidence and relevant deployment conditions in `status_notes`.

## Authoring and Verification

1. Write UTF-8 JSON-LD with `@context`, `@id`, `author`, `timestamp`, `version`, and `statements`. When updating a document, increment `version` and preserve the effective timestamps of unchanged statements.
2. If the installed version supports it, run `vexctl validate vex.json`. Review its errors and warnings. [vexctl validation](https://github.com/openvex/vexctl#validating-documents).
3. Check that the intended consumer matches the artifact and vulnerability and interprets the status as intended.

**Examples**

* A file inventory confirms the shipped image omits the flagged dependency. Use `not_affected` with `component_not_present`.
* The rebuilt image contains the vendor's patched package. Mark that image `fixed`.
* Evidence for the shipped package's claimed backport is pending. Use `under_investigation`.
