# Seat Reservation

A seat reservation starts when the system holds one seat until its expiry time.

```mermaid
stateDiagram-v2
    [*] --> Held
    Held --> Confirmed: Confirm
    Held --> Released: Cancel
    Held --> Released: Expire
```

## States

| State     | Meaning                                                 |
| --------- | ------------------------------------------------------- |
| Held      | The seat is temporarily unavailable to other customers. |
| Confirmed | The seat is reserved for the customer.                  |
| Released  | The reservation no longer holds the seat.               |

## Transitions

| Current State | Event   | Preconditions                                 | Next State | Effects                                 |
| ------------- | ------- | --------------------------------------------- | ---------- | --------------------------------------- |
| Held          | Confirm | Payment succeeds before the hold expires.     | Confirmed  | Reserve the held seat for the customer. |
| Held          | Cancel  | The customer cancels before the hold expires. | Released   | Release the held seat.                  |
| Held          | Expire  | The hold has reached its expiry time.         | Released   | Release the held seat.                  |

## Invariants

* A reservation refers to the same seat throughout its lifecycle.
* A released reservation cannot hold or confirm a seat again.
