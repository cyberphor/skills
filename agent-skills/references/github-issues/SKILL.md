---
name: github-issues
description: Creates, reviews, and updates GitHub issues. Use when asked to create, review, or update GitHub issues.
compatibility: Requires network access and either a connected GitHub integration or an authenticated GitHub CLI (gh) with access to the target repository and permissions for the requested issue operation.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

If a connected GitHub integration is available, use it. Otherwise, check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.

* `gh` authenticated with access to the target repository

## Creating GitHub Issues

1. Search open and closed issues for related work. Return the existing issue URL when it covers the request.
2. Use an applicable repository issue template. When none exists, copy an appropriate starter from `assets/` and fill in the details.
3. Return drafts without publishing them. Create an issue only when the user explicitly requests it.
4. For multiline issue bodies with `gh`, use `--body-file`.
5. If creation times out, check whether the issue exists before retrying.
6. Read the new issue to verify its fields, then return its URL or report access and permission errors.

### Issue Templates

* Draft a documentation issue using [template-documentation.md](assets/template-documentation.md)
* Draft a bug report using [template-bug.md](assets/template-bug.md)
* Draft a feature request using [template-feature.md](assets/template-feature.md)

## Reviewing GitHub Issues

1. Read the issue body and relevant comments.
2. Check linked pull requests when they affect issue status.
3. Identify missing information, unclear requirements, and unresolved questions.
4. Report the issue URL, current state, and findings. Keep reviews and triage read-only.

## Updating GitHub Issues

1. Read the issue and identify the requested changes. For draft requests, return proposed changes without applying them.
2. Apply only edits, comments, or state changes the user explicitly requests. Preserve unrelated text and metadata.
3. For multiline issue text or comments with `gh`, use `--body-file`.
4. If a comment request times out, check whether the comment exists before retrying.
5. Read the issue again to verify the requested fields, state, or comment, then return its URL or report access and permission errors.

## Examples

1. List open bugs with `gh issue list --label bug`, read relevant discussions with `gh issue view`, and summarize status and blockers.
2. Check for duplicate documentation requests, fill out the documentation template, and create an issue only when asked.
3. Confirm completion evidence before closing an issue, then read it again to verify its state.

See the [GitHub CLI issue reference](https://cli.github.com/manual/gh_issue) for command options
