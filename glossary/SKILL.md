---
name: glossary
description: Maintains a glossary to capture domain-specific language. Use when discussing what something means.
compatibility: The add-term CLI uses Unix directory locking. Installing from source requires Rust 1.89 or later, Cargo, and Make. Cargo needs registry access to fetch uncached dependencies.
metadata:
  author: Victor Fernandez III
---

## How to Keep a Glossary

* If there isn't a glossary (i.e., `GLOSSARY.md`), offer to create one. 
* When creating or editing a glossary, use [the provided template](assets/template-glossary.md) and make sure terms stay in alphabetical order. 
* If the glossary doesn't contain a entry for the topic being discussed, offer to add one. 
* If what the user is saying conflicts with how a given topic is defined in the glossary, point out the difference and ask which meaning applies.
* Use edge cases to clarify where related concepts interact and how they differ.
* Do not put anything other than definitions in the glossary. 

## Add a Term

If `add-term` is unavailable, run `make` in the skill's [scripts/add-term](scripts/add-term/Makefile) directory. From the directory containing `GLOSSARY.md`, run `add-term` with the term and its definition as two arguments. The command inserts the term alphabetically and reports an error if that term already exists.

```bash
add-term "Book copy" "An individual physical copy of a book."
```

## Examples

* [Start a glossary for library lending](references/example-library-glossary.md)
* [Add a term to a seat reservation glossary](references/example-seat-hold.md)
* [Resolve an ambiguous revision term](references/example-revision-meaning.md)
