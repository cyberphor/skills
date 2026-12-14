## Decision

**What are we proposing and/or going to do?**

We will replace subnet discovery by tag with a required `subnet_ids` input in the Terraform module. Each caller will pass the subnet IDs from its environment's network configuration.

## Context

**What is motivating this change?**

The module currently queries subnet tags to select where workloads run. Adding another subnet with the same tag can change the resources selected by a later plan.

## Consequences

**What will become easier to do because of this change?**

Reviewing which subnets a deployment will use and tracing each network choice back to the caller's configuration.

**What will become harder to do because of this change?**

Adopting the new module version because callers must supply subnet IDs and verify that the first plan keeps their existing network configuration.

**How does this change increase or reduce the current level of risk (in the context of security, privacy, financial, and/or performance)?**

Explicit inputs reduce the chance of selecting a subnet because of a tag change. Incorrect IDs can still cause placement errors, so reviewers will check the proposed subnet set before applying the first plan.

## Status

**What is the status of this change (i.e., proposed, accepted, rejected, deprecated, or superseded)?**

Accepted.

**If the change has been superseded, what URL can we use to read and reference the new Architecture Decision Record?**

n/a
