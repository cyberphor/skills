# Python Project Tooling

## Tests

Follow the repository's existing test framework and layout.

* Test observable behavior, not implementation details.
* Give assertions useful failure messages when the framework does not already provide them.
* Keep fixtures and setup proportional to the behavior under test.
* Cover expected failures and boundary conditions when they are part of the contract.
* Prefer deterministic tests and explicit inputs.
* Do not add mocking when a simpler isolated test is sufficient.

## Dependencies and Tooling

Prefer the Python standard library when it cleanly solves the problem.

When a dependency is already present and is the repository's established abstraction, use it rather than introducing a competing implementation.

Respect the project's formatter, linter, type checker, dependency manager, and test runner. Do not silently replace project tooling.

Prefer `uv` for Python dependency and environment management and project commands unless explicit user or repository requirements specify another tool. Use `uv sync` to prepare the project environment and `uv run` to execute commands within it.

## Makefiles

Read and apply `makefile` from the active skill catalog or [sibling skill](../../makefile/SKILL.md) when creating or modifying a Makefile. Reuse it if already loaded.

Include a root `Makefile` when creating a Python project. When changing a project, reuse its existing Makefile and align affected tasks with the `makefile` skill. Expose applicable routine tasks such as `build`, `run`, `test`, `check`, and `format` using the repository's required tools. Include only tasks that apply to the project. Standalone snippets do not require a Makefile.
