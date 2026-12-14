## Decision

**What are we proposing and/or going to do?**

We will use a multi-stage build for the service container image. The build stage compiles a statically linked executable. The runtime stage contains the executable and the CA certificates it needs for outbound TLS.

## Context

**What is motivating this change?**

The current runtime image contains the compiler and build tools. A review of the service's runtime requirements identified the executable and CA certificates as the only files it needs from the image.

## Consequences

**What will become easier to do because of this change?**

Reviewing the runtime image contents and transferring the smaller image to deployment environments.

**What will become harder to do because of this change?**

Investigating failures from inside the running container because the runtime image has no shell. Operators will use logs and a separate debug image.

**How does this change increase or reduce the current level of risk (in the context of security, privacy, financial, and/or performance)?**

Removing build tools reduces the software shipped to production. A missing runtime dependency could break startup or TLS, so the pipeline will exercise both in a smoke test built around the final image.

## Status

**What is the status of this change (i.e., proposed, accepted, rejected, deprecated, or superseded)?**

Accepted.

**If the change has been superseded, what URL can we use to read and reference the new Architecture Decision Record?**

n/a
