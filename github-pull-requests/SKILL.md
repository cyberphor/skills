---
name: github-pull-requests
description: Creates, reviews, and updates GitHub pull requests. Use when asked to create, review, or update GitHub pull requests.
compatibility: Requires network access and either a connected GitHub integration or an authenticated GitHub CLI (gh) with access to the target repository and permissions for the requested operation.
metadata:
  author: Victor Fernandez III
---

## Creating Pull Requests

1. Identify the target repository, base branch, and head branch. For a fork, identify the head repository and owner.
2. Check for an open pull request with the same head and base. If one exists, return its URL.
3. Compare the proposed changes with the base branch. Verify that the remote head contains the intended commits before opening the pull request.
4. Use the repository's pull request template when available. Summarize the reason for the change, its effects, and the tests run. Identify any tests skipped.
5. If the user requests draft text, return the title and body without publishing. If they request a draft pull request on GitHub, use draft mode.
6. Create the requested pull request. If creation times out, check for an existing pull request before retrying.
7. Verify the base, head, title, body, and draft status. Return the pull request URL.

## Reviewing Pull Requests

1. Read the description, linked issues, and existing review discussions. Record the head commit so you can identify which revision you reviewed.
2. Inspect the diff and surrounding code. Check the changed behavior against the stated requirements and relevant tests.
3. Check for regressions, incorrect results, and missing test coverage. Review automated checks and distinguish their results from tests you ran.
4. Report findings in order of severity. For each finding, cite the file and line, triggering conditions, and user impact.
5. If you find no defects, say so. Identify any unreviewed changes or remaining test gaps.
6. Keep reviews read-only unless the user requests a GitHub submission. Before submitting, recheck the head commit and reassess any new changes.

## Updating Pull Requests

1. Read the current pull request and identify the requested changes. For draft feedback or proposed edits, return the text without publishing.
2. Apply only the requested edits, comments, or state changes. Preserve unrelated text, metadata, and reviewer selections.
3. For code changes, verify the head repository and branch before pushing. Run relevant tests and confirm that the pull request includes the new commits.
4. If a comment request times out, check the discussion before retrying.
5. Read the pull request again to verify the changes. Return its URL and report any incomplete operations or failed checks.

## Examples

* [Create a Pull Request](references/example-create-pull-request.md)
* [Review a Pull Request](references/example-review-pull-request.md)
* [Update a Pull Request](references/example-update-pull-request.md)

See the [GitHub CLI pull request reference](https://cli.github.com/manual/gh_pr) for command options.
