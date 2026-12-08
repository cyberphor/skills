---
name: enumerate-aggregates
description: Documents domain aggregates and the rules they enforce. Use when asked to identify or document a project's aggregates.
compatibility: Requires Python 3.9 or later to render the bill.
metadata:
  author: Victor Fernandez III
---

# How to Enumerate Aggregates

An aggregate is a group of domain objects that the system changes as one unit to preserve business rules.

* Use the existing bill of aggregates or create `AGGREGATES.md`.
* Use terms from the project glossary to name each aggregate and its root.
* Record what each aggregate owns and the invariants it must preserve when it changes.

## Generate the Bill

From the skill directory, run the [aggregates script](scripts/enumerate_aggregates.py). Pass a JSON array of aggregates on standard input. Review the Markdown before saving it or merging it into an existing bill.

```bash
python3 scripts/enumerate_aggregates.py <<'JSON'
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
