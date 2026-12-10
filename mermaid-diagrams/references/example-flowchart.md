# Review a Pull Request

This flowchart shows how a reviewer checks a pull request and routes it for changes or approval.

```mermaid
flowchart TD
    accTitle: Pull Request Review
    accDescr: A reviewer approves a pull request or requests changes. Revised pull requests return to review.

    start([Pull request opened]) --> review[Review changes]
    review --> ready{"Changes ready?"}
    ready -->|No| changes[Request changes]
    changes --> update[Author revises pull request]
    update --> review
    ready -->|Yes| approve[Approve pull request]
```
