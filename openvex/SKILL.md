---
name: openvex
description: Creates, reviews, and updates OpenVEX statements. Use when you encounter vulnerabilities or when you are asked to create, review, or update OpenVEX statements. 
compatibility: Requires `vexctl`, vulnerability evidence, and product evidence.
metadata:
  author: Victor Fernandez III
---

## Creating OpenVEX statements

* Use `vexctl` to create OpenVEX statements
* When setting the status of an OpenVEX statement to `not_affected`, always include an argument for both the `justification` and `impact_statement` fields
* Arguments for the `impact_statement` field must compare the identity and network access available against what is required to exploit the vulnerability

## Reviewing OpenVEX statements

1. Check that the document parses and follows the OpenVEX specification
2. Confirm each vulnerability identifier and product identifier match the evidence and intended artifact
3. Check each status and any justification, action, impact, or status notes against the evidence
4. If available, run `vexctl validate vex.json` and resolve reported errors. Review warnings against the [vexctl validation guidance](https://github.com/openvex/vexctl#validating-documents)
5. Confirm the intended consumer matches the artifact and vulnerability and interprets the status as intended

## Updating OpenVEX statements

1. Preserve statements outside the requested scope
2. Update only statements supported by new evidence
3. Increment the document `version` and set the document `timestamp`; preserve the effective timestamps of unchanged statements
4. Validate the revised document and check how the intended consumer interprets it

## Deleting OpenVEX statements

Remove a statement only when the product or vulnerability is out of scope and the document owner confirms removal. Increment the document version and timestamp, then validate the document

**Example**

For a component absent from an artifact, use `not_affected` with a `vulnerable_code_not_present` justification and record the artifact inspection in `status_notes`. Do not use `fixed` unless the identified artifact contains the fix
