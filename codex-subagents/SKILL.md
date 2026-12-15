---
name: codex-subagents
description: Creates Codex subagents. Use when asked to create a Codex subagent.
compatibility: Requires cargo, make, and rustc to install agentfactory from source.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

Check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.
  * `cargo`
  * `make`
  * `rustc`

## Creating a Codex Subagent

1. Check if `agentfactory` is installed. If it is not, compile it using the provided [Makefile](./scripts/agentfactory/Makefile). 
2. Use `agentfactory` to create a Codex agent. 

## Examples

* [Create a Go review agent](references/example-go-reviewer.md)
* [Give a documentation agent two skills](references/example-documentation-agent.md)
* [Set a review agent's reasoning effort](references/example-test-reviewer-settings.md)
