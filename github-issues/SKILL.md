---
name: github-issues
description: Reads, summarizes, and manages GitHub issues. Use when asked to find, triage, draft, create, edit, comment on, close, or reopen GitHub issues.
compatibility: Requires network access and either a connected GitHub integration or an authenticated GitHub CLI (gh) with access to the target repository and permissions for the requested issue operation.
metadata:
  author: Victor Fernandez III
---

## Find and Read Issues

1. Identify the host, repository, and issue number from the issue URL or the user's context. For a bare issue number, resolve the repository from the current Git remote or ask if it is ambiguous.
2. Prefer the connected GitHub tools when they support the operation. With `gh`, pass `--repo [HOST/]OWNER/REPO` to scope repository commands. A local checkout is optional.
3. Search using the requested state, labels, assignee, or date range. `gh issue list` defaults to 30 open issues. Set `--state all` when both states matter and check pagination or result limits before reporting totals.
4. Read the issue body and relevant comments before summarizing or making changes. Check linked pull requests when they bear on the issue's status. Report the issue link, current state, and any open questions relevant to the request.

## Draft and Apply Changes

1. Before creating an issue, search for related open and closed issues and check the repository's issue templates in `.github/ISSUE_TEMPLATE/`. Reuse an existing issue when it already covers the request. Use the applicable template and include enough context for maintainers to act.
2. Keep draft and triage requests read-only. When the user explicitly requests a GitHub change, apply the requested operation to the identified issue or repository. Preserve existing text and metadata outside the requested edit. Use `--body-file` for multiline issue text or comments with `gh`.
3. Read the issue back after creating or updating it. Verify the requested fields, state, or comment, and return the issue URL. If a create or comment request times out, check whether it succeeded before retrying to avoid duplicates. Report any access or permission error that blocks the operation.

## Examples

**Summarize open bugs.** List the matching issues, check whether the list reached the limit, and read relevant discussions before reporting status and blockers.

```sh
gh issue list --repo OWNER/REPO --state open --label bug --limit 100 \
  --json number,title,url,assignees,updatedAt
gh issue view 42 --repo OWNER/REPO --json title,body,state,comments,url
```

**File a documentation issue.** After checking for duplicates, prepare a temporary `issue.md` using the repository template. Submit it when the user asks to file the issue and verify the returned URL.

```sh
gh issue create --repo OWNER/REPO --title 'Document the configuration reload command' \
  --body-file issue.md
```

**Close a completed issue.** Confirm the issue number and the completion evidence, close it as requested, and verify the result.

```sh
gh issue close 42 --repo OWNER/REPO --reason completed
gh issue view 42 --repo OWNER/REPO --json state,url
```

See the [GitHub CLI issue reference](https://cli.github.com/manual/gh_issue) for command options.
