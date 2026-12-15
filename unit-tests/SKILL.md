---
name: unit-tests
description: Flags unclear or nondeterministic unit tests, weak assertions, and missing edge cases. Use when asked to review or audit a project's unit tests.
metadata:
  author: Victor Fernandez III
---

# Reviewing Unit Tests

1. Identify the languages used in the project.
2. For each language, check for unit tests.
3. If a language has no unit tests, report it and skip that language.
4. Flag any unit test that:
   * Tests more than one behavior
   * Tests implementation instead of behavior
   * Is more clever than clear
   * Is not deterministic (depends on time, network, randomness, test order, etc.)
   * Has no meaningful assertion
5. Flag tests that mock code that lives in this repo. Exception: wrappers around databases, APIs or other outside services.
6. Report missing edge cases by name (ex: "no test for empty input").
7. For each finding, give the file, line, rule broken and why. For missing edge cases, give the file and function that lack coverage.

## Examples

* [Find a timing-dependent test](references/example-nondeterministic-deadline.md)
* [Find an assertion that misses the expected result](references/example-weak-assertion.md)
* [Name a missing edge case](references/example-empty-input.md)
