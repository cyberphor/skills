---
name: first-principles
description: Records the first principles that guide a project. Use when asked to identify or document a project's first principles.
compatibility: The generator requires Cargo and Rust 1.89 or later. The first build may need network access to download dependencies.
metadata:
  author: Victor Fernandez III
---

# First Principles

First principles distill topics into its essential facts and constraints. They help define problems, form hypotheses, derive requirements, and evaluate solutions.

* Ask the user to define the topic and its scope. Ask one question at a time.
* Ask what the user considers fundamentally true within that scope.
* For each statement, ask why it holds and which assumptions it depends on.
* Test those assumptions with the user. Separate facts from assumptions and constraints from conventions.
* Split compound statements into individual claims. Check that each claim holds across possible implementations. Leave solution design for later.
* Remove redundant claims and claims that follow from another principle. Write each principle as one concise, declarative sentence that stands on its own.
* Propose missing principles for the user to consider. Continue until the user agrees that the principles cover the topic.
* Record the agreed principles in a `PRINCIPLES.md` file at the project root. List unresolved assumptions and questions separately.

## Documenting First Principles

From the skill directory, run the [first principles generator](scripts/first-principles/Cargo.toml). Pass the principles and any open questions as JSON on standard input. Review the Markdown before saving it or merging it into the file.

```bash
cargo run --quiet --locked --manifest-path scripts/first-principles/Cargo.toml <<'JSON'
{
  "principles": ["A library lends individual physical copies."],
  "open_questions": ["Can a borrower renew an overdue loan?"]
}
JSON
```

## Examples

* [Library checkout](references/example-library-checkout.md)
* [Seat reservation](references/example-seat-reservation.md)
* [Document revision](references/example-document-revision.md)
