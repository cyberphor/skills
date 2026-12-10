# Track a Support Ticket

This state diagram shows a support ticket lifecycle and the events that move it between states.

```mermaid
stateDiagram-v2
    accTitle: Support Ticket Lifecycle
    accDescr: An agent takes an open ticket and resolves it. The customer can reopen it or confirm closure.

    [*] --> Open: ticket created
    Open --> Assigned: agent accepts
    Assigned --> Resolved: issue fixed
    Resolved --> Open: customer reopens
    Resolved --> Closed: customer confirms
    Closed --> [*]
```
