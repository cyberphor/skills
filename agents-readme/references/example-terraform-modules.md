# AGENTS.md

## Purpose

Reduce the effort required to maintain consistent Terraform modules across the organization.

## Desired Outcome

Teams can provision supported cloud infrastructure with reusable modules that meet security and reliability requirements.

## Capabilities

* Provision supported cloud resources with versioned Terraform modules
* Validate module inputs and outputs
* Apply organization security defaults
* Test module plans against supported Terraform and provider versions

## Standards of Success

| Metric | Eval | Measurement | Judgment |
| --- | --- | --- | --- |
| Module validation pass rate | Run formatting and validation for every module and divide passing modules by total modules, then multiply by 100 (standard: at least 98%) | 99% | `PASS` |
| Security policy compliance | Scan every module plan and divide plans without policy violations by total plans, then multiply by 100 (standard: exactly 100%) | 96% | `FAIL` |
| Reusable module coverage | Divide supported infrastructure patterns with a maintained module by total supported patterns, then multiply by 100 (standard: at least 90%) | 92% | `PASS` |
