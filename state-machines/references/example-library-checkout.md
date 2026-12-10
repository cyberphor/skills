# Library Book Copy

Each physical copy has its own checkout state.

```mermaid
stateDiagram-v2
    state "On loan" as OnLoan
    [*] --> Available
    Available --> OnLoan: Check out
    OnLoan --> Available: Return
```

## States

| State     | Meaning                     |
| --------- | --------------------------- |
| Available | The copy has no open loan.  |
| On loan   | The copy has one open loan. |

## Transitions

| Current State | Event     | Preconditions                               | Next State | Effects                   |
| ------------- | --------- | ------------------------------------------- | ---------- | ------------------------- |
| Available     | Check out | The borrower has an active library account. | On loan    | Open a loan for the copy. |
| On loan       | Return    | The return identifies the copy.             | Available  | Close the open loan.      |

## Invariants

* A copy has at most one open loan.
* A rejected event leaves the copy and its loans unchanged.
