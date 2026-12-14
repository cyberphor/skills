---
name: adr
description: Creates, reviews, and/or updates Architecture Decision Records (ADRs). Use when asked to create, review, and/or update an ADR.
compatibility: Requires cargo, make, and rustc to install adrfactory from source.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

Check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.

* `cargo`
* `make`
* `rustc`

## Creating an ADR

1. Check if `adrfactory` is installed. If it is not, run `make` in the skill's [scripts/adrfactory](./scripts/adrfactory/Makefile) directory.
2. Use `adrfactory` to create ADRs. 
