---
name: make-an-agent
description: Creates agents that can be used by Codex. Use when asked to create an agent.
compatibility: Requires cargo, make, and rustc to install agentfactory from source.
metadata:
  author: Victor Fernandez III
---

# How to Make an Agent

## Prerequisites

Check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.
  * `cargo`
  * `make`
  * `rustc`

## Creating a Codex Agent

If the user does not specify what harness they are using, assume it's Codex and following the instructions below. 

1. Check if `agentfactory` is installed. If it is not, compile it using the provided [Makefile](./scripts/agentfactory/Makefile). 
2. Use `agentfactory` to create a Codex agent. 
