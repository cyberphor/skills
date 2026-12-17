# AGENTS.md

## Purpose

Reduce the time staff spend coordinating shared equipment.

## Desired Outcome

Staff can reserve equipment without asking a coordinator to check availability.

## Capabilities

* Show equipment availability for a requested time slot
* Confirm a reservation only when the equipment is still available

## Standards of Success

| Metric | Eval | Measurement | Judgment |
| --- | --- | --- | --- |
| Valid reservation completion rate | Run the booking fixtures, divide confirmed valid requests by all valid requests, and multiply by 100 (standard: at least 98%) | 99% | `PASS` |
| Overlapping reservations | Submit concurrent requests for the same equipment and time slot, then count confirmed reservation pairs that overlap (standard: exactly 0) | 0 | `PASS` |
