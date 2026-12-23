---
name: grype
description: Outlines how to use Grype. Use when using Grype.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

* If any of the following tools are not installed, stop what you are doing and flag what is missing:
  * Grype

## Using Grype

* Only scan SBOMs, not source directories
* Create an SBOM if one is not specified
* Use the `medium` severity if one is not specified
* Consider the scan a failure if any findings greater than or equal to the severity level used are reported
