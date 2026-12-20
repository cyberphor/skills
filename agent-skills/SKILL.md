---
name: agent-skills
description: Creates, reviews, and updates agent skills. Use when asked to create, review, or update an agent skill.
metadata:
  author: Victor Fernandez III
---

## Frontmatter

* Use the subject of the skill as the name of the skill, but do not include verbs
* Good examples of skill names: go, rust, mermaid-diagrams, owsap-zap
* Bad examples of skill names: write-go, how-to-create-mermaid-diagrams, zap (not specific enough)
* For the description field, only use these words to describe what the skill does: create, review, update, delete
* Good examples of the description field: `Use when asked to create Python code`, `Use when asked to review group chats`
* Split descriptions into two sentences: use the first sentence to describe, in present tense, what the skill does (e.g., `Writes Python code`) and use the second sentence to describe when to invoke the skill (e.g., `Use when asked to create, review, or update Python code`)
* In the `compatibility` field, list only the required tools, permissions, credentials, network routes, and domain names you can identify explicitly

## Body Content

* Structure the body in lifecycle phases of the topic (i.e., create, review, update, and delete)
* For lifecycle phases of the topic that could be automated, make CLI-based tools, in Rust, that align with the Unix philosophy of "do one thing and do it well"
* If tools are required to execute the skill, include a prerequisites section with instructions to stop if the tools are not installed
* If there is a specification relevant to the skill, use it to inform how the skill's body content is organized (ex: the sections in the `markdown` skill were chosen based on the sections in [the original specification for Markdown](https://daringfireball.net/projects/markdown/syntax); the sections in the `python` skill were chosen based on the sections in [the Python standard library reference manual](https://docs.python.org/3/library/index.html))
* Use fenced code blocks
* Start fenced code blocks at the left margin, outside lists
* Preserve the indentation required by the code itself
* Include one to three examples that show how to apply the skill
* Avoid punctuation at the end of sentences in unordered lists to help reduce the number of tokens consumed by the agent using the skill

## Progressive Disclosure

* Keep the `SKILL.md` file less than 100 lines

## Optional Directories

**References**  

* Use `references/` for examples and additional guidance

**Assets**  

* Use `assets/` for files the skill uses or copies, such as images, templates, and configuration files
* When relevant, include an `assets` directory for templates mentioned in the skill
* Prefix files that contain a template with `template-`

**Scripts**  

* The `scripts` directory is for providing tools agents will run to execute the skill
* Ensure there is a .gitignore scoped to any tools created for the skill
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

* [GitHub issues with templates in `assets/`](references/github-issues/SKILL.md)
* [MUI components with examples in `references/`](references/mui-components/SKILL.md)
* [CTF challenges with `ctffactory` in `scripts/`](references/ctf-challenges/SKILL.md)
