---
name: github-issues
description: Creates, reviews, and updates GitHub issues. Use when asked to create, review, or update GitHub issues.
compatibility: Requires network access and either a connected GitHub integration or an authenticated GitHub CLI (gh) with access to the target repository and permissions for the requested issue operation.
metadata:
  author: Victor Fernandez III
---

## Creating Issues

1. Search open and closed issues for related work. If an existing issue covers the request, return its URL to avoid a duplicate.
2. Use the applicable template in `.github/ISSUE_TEMPLATE/` if available. Draft a clear title and provide enough context for maintainers to act.
3. For draft requests, return the draft without publishing it. Create the issue only when the user explicitly requests it. With `gh`, use `--body-file` for multiline text.
4. If creation times out, check whether the issue exists before retrying.
5. Read the new issue to verify the requested fields. Return its URL or report any access or permission error.

## Reviewing Issues

1. Read the issue body and relevant comments before reviewing or updating an issue.
2. Check linked pull requests when they affect the issue's status.
3. Identify missing information, unclear requirements, and unresolved questions.
4. Report the issue URL, current state, and findings relevant to the request. Keep reviews and triage read-only.

## Updating Issues

1. Review the issue and identify the requested changes. For draft requests, return the proposed changes without applying them.
2. Apply only the edits, comments, or state changes the user explicitly requests. Preserve unrelated text and metadata.
3. With `gh`, use `--body-file` for multiline issue text or comments. If a comment request times out, check for the comment before retrying.
4. Read the issue again to verify the requested fields, state, or comment. Return its URL or report any access or permission error.

## Examples

* [Summarize Open Bugs](references/example-summarize-open-bugs.md)
* [File a Documentation Issue](references/example-file-documentation-issue.md)
* [Close a Completed Issue](references/example-close-completed-issue.md)

See the [GitHub CLI issue reference](https://cli.github.com/manual/gh_issue) for command options.
