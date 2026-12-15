---
name: python
description: Writes or updates Python source, tests, and code examples in the user's concise, explicit style. Use when asked to create or update Python modules, services, parsers, or automation, including Python changes within a larger task.
compatibility: Running checks requires the project's Python interpreter and configured tools. Prefer uv for dependency and environment management unless the project uses another tool.
metadata:
  author: Victor Fernandez III
---

Use this skill to produce Python that is explicit, readable, typed, and operationally simple.

## Prose

Read and apply `technical-writing` from the active skill catalog or [sibling skill](../technical-writing/SKILL.md) when drafting or revising READMEs, documentation, command help, explanatory comments, or docstrings. Reuse it if already loaded. Preserve Python comment and docstring formats and the code conventions below.

## Precedence

Follow rules in this order:

1. The user's explicit instructions.
2. Repository-local instructions and configuration.
3. This skill.
4. Established conventions where this skill leaves a choice open.

Apply these preferences to the functions and code being changed, including small directly related changes needed for consistency. Established inconsistent style alone does not override these preferences. Preserve behavior, public interfaces, and required tooling unless the task calls for changing them. Avoid unrelated project-wide renames, restructuring, or reformatting.

Before writing code, inspect the nearest relevant Python files plus `pyproject.toml`, tests, and lint or formatting configuration when available.

## Apply the Relevant Guidance

Keep functions focused and explicit. Use descriptive names, guard clauses, clear orchestration, and framework-native patterns. Keep side effects visible. Read the relevant guidance before editing.

* [Code style](references/style.md) covers package names, imports, comments, docstrings, and formatting.
* [Program structure](references/program-structure.md) covers typed interfaces, configuration, control flow, and actionable errors. Validate assumptions at the boundary and keep secrets out of source and error messages.
* [Services and I/O](references/services-and-io.md) covers paths, serialization, asynchronous HTTP, and entrypoints. Keep startup separate from import, preserve asynchronous behavior, and keep data processing separate from orchestration where either becomes non-trivial.
* [Project tooling](references/project-tooling.md) covers tests, dependencies, and Makefiles. Follow the repository's configured tools and prefer deterministic tests that check observable behavior.

## Examples

Read the examples relevant to the change.

* For configuration and startup, see a [configured module](references/example-small-module-with-configuration.md), [required startup configuration](references/example-required-startup-configuration.md), a [FastMCP service](references/example-fastmcp-service-entrypoint.md), and [FastAPI lifespan](references/example-fastapi-lifespan-orchestration.md).
* For control flow and interfaces, see [provider dispatch](references/example-explicit-provider-dispatch.md), a [branching loop](references/example-explicit-loop-for-branching-logic.md), a [focused transformation](references/example-focused-transformation.md), and [avoiding unnecessary abstraction](references/example-avoid-unnecessary-abstraction.md).
* For I/O and applications, see a [domain parser](references/example-domain-parser.md), [async HTTP integration](references/example-async-http-integration.md), and a [Django Ninja router](references/example-django-ninja-router.md).
* For verification and prose, see a [pytest test](references/example-pytest-example.md) and [comments](references/example-comments.md).

Adapt names, frameworks, error handling, and configuration to the repository.

## Final Check

Before finishing a Python change:

* Confirm touched code follows these preferences and explicit repository instructions and configuration.
* Remove unused imports and dead code introduced by the change.
* Confirm types are useful and accurate.
* Check comments and docstrings for signal rather than narration.
* Confirm required configuration fails clearly.
* Confirm errors do not expose sensitive data.
* Run the relevant formatter, linter, type checker, and tests when available.
* Avoid unrelated formatting or refactoring churn.
