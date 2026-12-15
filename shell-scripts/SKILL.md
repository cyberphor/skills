---
name: shell-scripts
description: Creates, updates, and troubleshoots shell scripts. Use when asked to create, update, or troubleshoot shell scripts.
compatibility: Syntax checks require a POSIX-compatible sh. Behavior checks use the target shells and utilities. Use ShellCheck when available.
metadata:
  author: Victor Fernandez III
---

## Writing Shell Scripts

* Use functions to abstract and name units of work
* Prefer using `main` as the entrypoint to the script to make it easier for other developers to orient themselves in the script
* Write syntax in a way that is compliant with the [POSIX Shell and Utilities specification](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/contents.html)
* When constants are involved, define them at the top - not throughout the script
* When using `mktemp`, use three `X`s as the default naming convention

* Quote expansions by default
* Use `"$@"` to forward positional arguments and `set --` to build an argument list when appropriate
* Use `[ ... ]` for tests and `case` to dispatch on options or values
* Prefer direct control flow and small functions
* Keep side effects and error handling visible
* Send diagnostics to standard error and return meaningful exit statuses
* Do not suppress command failures without handling them
* Treat untrusted text as data
* Avoid `eval` and avoid building commands as strings
* Use `--` before path operands when the invoked command supports it, and use `read -r` to preserve backslashes
* Be careful with globbing, word splitting, command substitution, and locale-sensitive text processing
* Use parameter expansion for simple defaults and prefixes
* Select `printf` over `echo` when escape or option interpretation could be ambiguous
* Keep pipelines and redirections visible so reviewers can understand which command receives each input
* Check expected failures explicitly, including when `set -e` is in use
* When each stage of a pipeline must succeed, structure the work so you can check each stage's status
* Use `trap` for cleanup of temporary files and other resources
* Create a private scratch directory before writing temporary files
* Quote its path and remove only paths the script created
* Keep cleanup safe when it runs after partial setup
* Run `sh -n` and, when available, `shellcheck --shell sh`
* Exercise the changed behavior with isolated fixtures under the target shells
* Cover paths with spaces, empty inputs, command failures, cleanup, and exit statuses where applicable


## Examples

* [Preserve file paths containing spaces](references/example-path-with-spaces.md)
* [Clean up private temporary files](references/example-private-scratch.md)
* [Keep both command failures visible](references/example-pipeline-status.md)
