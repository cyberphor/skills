# Package a Skill-Specific Rust CLI

A glossary skill needs to insert terms in order and reject duplicates. Ask whether the user prefers a CLI wrapper if the tool could handle most of the requested skill. If they choose a CLI, put reusable logic in `src/lib.rs` and argument handling behind a thin `src/main.rs`. Include the Cargo manifest, lockfile, Makefile, and a `.gitignore` that excludes `target/`.

The [glossary skill](../../glossary/SKILL.md) keeps its source in [scripts/add-term](../../glossary/scripts/add-term/Cargo.toml). It documents build requirements in frontmatter and shows how to call the installed command from a directory containing a glossary.

```sh
add-term "Book copy" "An individual physical copy that the library can lend."
```

Check that a new term is inserted in order, that a duplicate is reported without changing the file, and that the documented installation command works.
