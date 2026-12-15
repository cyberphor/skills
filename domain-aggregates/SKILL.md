---
name: domain-aggregates
description: Documents domain aggregates and the rules they enforce. Use when asked to identify or document a project's aggregates.
compatibility: The generator requires Cargo and Rust 1.89 or later. The first build may need network access to download dependencies.
metadata:
  author: Victor Fernandez III
---

# Domain Aggregates

An aggregate is a group of domain objects that the system changes as one unit to preserve business rules.

* Update the project's existing aggregate documentation or create `AGGREGATES.md`.
* Use terms from the project glossary to name each aggregate and its root.
* Record what each aggregate owns and the invariants it must preserve when it changes.

## Documenting Domain Aggregates

From the skill directory, run the [domain aggregates generator](scripts/domain-aggregates/Cargo.toml). Pass a JSON array of aggregates on standard input. Review the Markdown before saving it or merging it into the existing file.

```bash
cargo run --quiet --locked --manifest-path scripts/domain-aggregates/Cargo.toml <<'JSON'
[
  {
    "name": "Library Book Copy",
    "root": "Book copy",
    "owns": ["Loans for this copy"],
    "invariants": ["A copy has at most one open loan."]
  }
]
JSON
```

## Examples

* [Library checkout](references/example-library-checkout.md)
* [Seat reservation](references/example-seat-reservation.md)
* [Document revision](references/example-document-revision.md)
