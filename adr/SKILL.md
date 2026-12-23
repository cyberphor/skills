---
name: adr
description: Creates Architecture Decision Records (ADRs). Use when creating, reviewing, or updating ADRs.
compatibility: Requires cargo, make, and rustc to install adrfactory from source.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

Check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.

* `cargo`
* `make`
* `rustc`

## Creating ADRs

1. Check if `adrfactory` is installed. If it is not, run `make` in the skill's [scripts/adrfactory](./scripts/adrfactory/Makefile) directory.
2. Check for existing ADRs to verify the decision has not been documented before. 
3. Use `adrfactory` to create ADRs for new decisions. 

## Reviewing ADRs

* If the ADR does not follow the guidance in the [Creating ADRs](#creating-adrs) section, flag what is wrong and propose the changes required to make it acceptable
