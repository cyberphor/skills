---
name: agent-skills
description: Writes or updates agent skills. Use when asked to create or update an agent skill.
metadata:
  author: Victor Fernandez III
---

## Frontmatter

* Use the subject of the skill as the name of the skill, but do not include verbs
* Good examples of skill names: go, rust, mermaid-diagrams, owsap-zap
* Bad examples of skill names: write-go, how-to-create-mermaid-diagrams, zap (not specific enough)
* For the description field, use words that either describe the lifecycle of the object within a given skill (e.g., `create`, `update`, and `delete`) or actions that can be performed against it (e.g., `review`)
* Good examples of the description field: `Use when asked to create Python code`, `Use when asked to review or summarize group chats`
* Split descriptions into two sentences: use the first sentence to describe, in present tense, what the skill does (e.g., `Writes Python code`) and use the second sentence to describe when to invoke the skill (e.g., `Use when asked to create, review, or update Python code`)
* In the `compatibility` field, list only the required tools, permissions, credentials, network routes, and domain names you can identify explicitly

## Body Content

* If majority of a skill can be distilled into a CLI-based tool, ask the user if they would prefer the skill to just be a wrapper around a CLI-based tool to save time and money
* Use Rust to write CLI-based tools specific to a skill
* If there is a specification relevant to the skill, use it to inform how the skill's body content is organized (ex: the sections in the `markdown` skill were chosen based on the sections in [the original specification for Markdown](https://daringfireball.net/projects/markdown/syntax); the sections in the `python` skill were chosen based on the sections in [the Python standard library reference manual](https://docs.python.org/3/library/index.html))
* Use fenced code blocks
* Start fenced code blocks at the left margin, outside lists
* Preserve the indentation required by the code itself
* Include three examples that show how to apply the skill
* Avoid punctuation at the end of sentences in unordered lists to help reduce the number of tokens consumed by the agent using the skill

## Progressive Disclosure

* Keep the `SKILL.md` file less than 100 lines

## Optional Directories

**References**  

* Use `references/` for examples and additional guidance
* Prefix files that contain an example with `example-`
* Use one file per example instead of one file for all examples (ex: if the skill involves writing code in Go, include one file for loops, one file for channels, etc)

**Assets**  

* Use `assets/` for files the skill uses or copies, such as images, templates, and configuration files
* When relevant, include an `assets` directory for templates mentioned in the skill
* Prefix files that contain a template with `template-`

**Scripts**  

* The `scripts` directory is for providing scripts agents will run to execute the skill
* Use the file layout below

```text
foo/
└── scripts/
    └── foo-factory/
        ├── .gitignore
        ├── Cargo.lock
        ├── Cargo.toml
        ├── Makefile
        └── src/
            ├── lib.rs
            └── main.rs
```

## Validation

* If installed, use the `skills-ref` tool to validate the skill's frontmatter

## Examples

* [Create a documentation skill](references/example-documentation-skill.md)
* [Move examples and a template out of a skill body](references/example-progressive-disclosure.md)
* [Package a skill-specific Rust CLI](references/example-rust-cli.md)
