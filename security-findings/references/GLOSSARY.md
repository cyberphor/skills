# Glossary

## Advisory

A document that explains the disposition of a [finding](#finding) and the [evidence](#evidence) that supports it.

## Credential detection

A [tool category](#tool-category) that finds exposed secrets, such as passwords, API keys, or tokens.

## Control

The means of managing [risk](#risk), such as policies, procedures, and guidelines. A control can be administrative, technical, or physical. A finding response may rely on a control managed by the project or a third party.

## DAST

Dynamic Application Security Testing. A method of checking a running application for security issues by interacting with it.

## Evidence

Information that supports the assessed [scope](#scope), [reachability](#reachability), exploitability, or response for a finding.

## False positive

A finding that does not meet the criteria of the [rule](#rule) that reported it.

## Finding

A result reported by a [scanner](#scanner) when it detects a violation of a rule. A finding can indicate a [vulnerability](#vulnerability), an error in how an app performs a task, or a formatting inconsistency that could make it difficult to update an app.

## Justification

An explanation of why an implemented control mitigates the risk associated with a scanner rule, or why a vulnerability does not affect a product.

## Malware detection

A security tool category that identifies malicious files or behavior.

## Mitigation

The result when an implemented control reduces the likelihood or impact of harm from a [threat](#threat) or vulnerability.

## OpenVEX

A format for recording whether a vulnerability affects a specific product and version, along with the justification for that status.

## Reachability

Whether an attacker or relevant execution path can reach affected code, a package, an artifact, or an endpoint in the assessed environment.

## Residual risk

The risk that remains after a control has been implemented.

## Risk

The potential for harm, measured by its likelihood and impact.

## Risk acceptance

The decision to accept risk without taking further action to reduce it.

## Risk avoidance

The decision to eliminate risk by removing its source. For example, a project can avoid the risk associated with a vulnerable feature by removing the feature.

## Risk reduction

The decision to reduce the likelihood or impact of risk by implementing a control.

## Risk transference

The decision to transfer the impact of risk to another entity. For example, a project can transfer some risk to a third party when that party operates a control that addresses the finding.

## Rule

The criteria a security tool uses to report a finding.

## Rule category

The type of security issue a rule detects, such as injection, information disclosure, or a supply chain issue.

## Scanner

A tool that applies rules to code, packages, artifacts, credentials, or running applications and reports findings. A scanner can use context to determine which findings a control addresses.

## SAST

Static Application Security Testing. A method of checking source code for security issues without running the application.

## SBOM

Software Bill of Materials. A list of the components and versions included in a software artifact.

## SCA

Software Composition Analysis. A method of identifying known vulnerabilities in third-party packages and dependencies.

## Scope

The affected code, function, package, artifact, or endpoint, including other occurrences of the same issue.

## Suppression

An instruction that tells a scanner to ignore a finding because an implemented control mitigates the associated risk.

## True positive

A finding that meets the criteria of the rule that reported it.

## Tool category

The kind of security issue a tool detects, such as malware detection, credential detection, SCA, SAST, or DAST.

## Threat

A circumstance or event that can cause harm by exploiting a vulnerability.

## Vulnerability

A weakness in software or configuration that a threat can exploit to cause harm.

## Vulnerability source

The origin of a vulnerability, such as a file, network connection, package, or running service.
