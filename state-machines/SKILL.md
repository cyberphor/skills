---
name: state-machines
description: Documents states, transitions, and invariants. Use when asked to describe or document the lifecycle of a domain entity.
compatibility: The generator requires Cargo and Rust 1.89 or later. The first build may need network access to download dependencies.
metadata:
  author: Victor Fernandez III
---

# State Machines

A state machine models a domain entity's lifecycle. It defines the entity's states and the events and conditions that govern each transition.

* Update the project's existing state machine documentation or create `STATE-MACHINES.md`.
* Define each state's meaning and mark the initial state.
* Record each transition's current state, event, preconditions, next state, and effects in a table.
* List the invariants that apply throughout the lifecycle.
* Show the transitions in a Mermaid state diagram.

## Documenting State Machines

From the skill directory, run the [state machines generator](scripts/state-machines/Cargo.toml). Pass a JSON array of state machines on standard input. Review the Markdown before saving it or merging it into the existing file.

```bash
cargo run --quiet --locked --manifest-path scripts/state-machines/Cargo.toml <<'JSON'
[
  {
    "name": "Library Book Copy",
    "summary": "Each physical copy has its own checkout state.",
    "initial": "Available",
    "states": {
      "Available": "The copy has no open loan.",
      "On loan": "The copy has one open loan."
    },
    "transitions": [
      {
        "current": "Available",
        "event": "Check out",
        "preconditions": "The borrower has an active library account.",
        "next": "On loan",
        "effects": "Open a loan for the copy."
      },
      {
        "current": "On loan",
        "event": "Return",
        "preconditions": "The return identifies the copy.",
        "next": "Available",
        "effects": "Close the open loan."
      }
    ],
    "invariants": [
      "A copy has at most one open loan.",
      "A rejected event leaves the copy and its loans unchanged."
    ]
  }
]
JSON
```

## Examples

* [Library checkout](references/example-library-checkout.md)
* [Seat reservation](references/example-seat-reservation.md)
* [Document revision](references/example-document-revision.md)
