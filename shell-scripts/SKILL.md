---
name: shell-scripts
description: Writes and reviews portable POSIX shell scripts. Use when asked to create, update, or troubleshoot shell scripts or shell automation.
compatibility: Requires a POSIX-compatible sh and the utilities invoked by the script. ShellCheck is optional.
metadata:
  author: Victor Fernandez III
---

# Shell Scripts

## Scope and Compatibility

Before editing, inspect the script, its callers, and the repository's instructions and tooling. Check how callers invoke the script, including in CI. Identify the target shells, operating systems, and utility dependencies.

Use `#!/bin/sh` for executable scripts. Check shell syntax and utility options against the [POSIX Shell and Utilities specification](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/contents.html). Verify that the target platforms implement the features you use. Document any required extensions or external dependencies.

## Readability and Structure

* Use descriptive names, lowercase with underscores for variables and functions, and uppercase for environment variables or true constants.
* Quote expansions by default. Use `"$@"` to forward positional arguments and `set --` to build an argument list when appropriate.
* Use `[ ... ]` for tests and `case` to dispatch on options or values.
* Prefer direct control flow and small functions. Keep side effects and error handling visible.
* Send diagnostics to standard error and return meaningful exit statuses. Do not suppress command failures without handling them.

## Inputs and Expansion

Treat untrusted text as data. Avoid `eval` and avoid building commands as strings. Use `--` before path operands when the invoked command supports it, and use `read -r` to preserve backslashes. Be careful with globbing, word splitting, command substitution, and locale-sensitive text processing.

Use parameter expansion for simple defaults and prefixes. Select `printf` over `echo` when escape or option interpretation could be ambiguous. Keep pipelines and redirections visible so reviewers can understand which command receives each input.

## Failures and Cleanup

Check expected failures explicitly, including when `set -e` is in use. When each stage of a pipeline must succeed, structure the work so you can check each stage's status.

Use `trap` for cleanup of temporary files and other resources. Create a private scratch directory before writing temporary files. Quote its path and remove only paths the script created. Keep cleanup safe when it runs after partial setup.

## Verification

Run `sh -n` and, when available, `shellcheck --shell sh`. Exercise the changed behavior with isolated fixtures under the target shells. Cover paths with spaces, empty inputs, command failures, cleanup, and exit statuses where applicable.

## Examples

Read the relevant example for [argument forwarding](references/example-forward-arguments.md), [file iteration](references/example-iterate-files.md), or [temporary-file cleanup](references/example-cleanup-temporary-file.md).
