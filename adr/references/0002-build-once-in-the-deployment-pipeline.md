## Decision

**What are we proposing and/or going to do?**

We will build, test, and scan the container image once per release candidate. The deployment pipeline will promote that same digest through staging and production. Each environment will supply its own runtime configuration.

## Context

**What is motivating this change?**

Staging and production currently build separate images from the same source revision. A dependency update between builds can leave production running an artifact that staging never tested.

## Consequences

**What will become easier to do because of this change?**

Tracing a production deployment back to staging results and rolling back to a previously approved digest.

**What will become harder to do because of this change?**

Supporting settings that were baked into the image because the application must read those settings at runtime.

**How does this change increase or reduce the current level of risk (in the context of security, privacy, financial, and/or performance)?**

Promotion by digest reduces the chance of deploying different contents than the ones tested in staging. Staging tests can still miss production-specific configuration errors, so deployment approval will include a review of the target environment's configuration.

## Status

**What is the status of this change (i.e., proposed, accepted, rejected, deprecated, or superseded)?**

Proposed.

**If the change has been superseded, what URL can we use to read and reference the new Architecture Decision Record?**

n/a
