---
name: gitlab-merge-requests
description: Creates, reviews, and updates GitLab merge requests. Use when asked to create, review, or update GitLab merge requests.
compatibility: Requires network access and either a connected GitLab integration or an authenticated GitLab CLI (glab) with access to the relevant projects and permissions for the requested operation.
metadata:
  author: Victor Fernandez III
---

## Creating Merge Requests

1. Identify the GitLab host, source project and branch, and target project and branch. Check both project paths when working across forks.
2. Check for an open merge request with the same source and target. If one exists, return its URL.
3. Review the diff against the target branch. Verify that the remote source branch contains the intended commits.
4. Use the applicable template from `.gitlab/merge_request_templates/` when available. Describe the change, its purpose, and the test results. Identify any tests skipped.
5. For draft text, return the title and description without publishing. For a draft merge request on GitLab, use draft mode.
6. Create the requested merge request. If creation times out, check for an existing merge request before retrying.
7. Verify the source, target, title, description, and draft status. Return the merge request URL.

## Reviewing Merge Requests

1. Identify the merge request by URL or by project and merge request number, such as `group/project!123`.
2. Read the description, linked issues, and review discussions. Record the latest source commit.
3. Inspect the diff and surrounding code for regressions and missing tests. Compare the behavior with the stated requirements.
4. Check pipeline results for the reviewed commit. Report tests you ran separately from pipeline results.
5. List findings in order of severity. For each finding, cite the file and line, triggering conditions, and impact.
6. If you find no defects, say so. Identify any unreviewed changes or remaining test gaps.
7. Keep reviews read-only unless the user requests submission to GitLab. Before submitting, check for new commits and review any changes.

## Updating Merge Requests

1. Read the current merge request and identify the requested changes. For proposed edits, return the draft without publishing.
2. Apply only the requested changes. Preserve unrelated text, labels, reviewer assignments, and discussion status.
3. For code changes, verify the source project and branch before pushing. Run relevant tests and confirm that the merge request includes the new commits.
4. If a comment request times out, check the discussion before retrying.
5. Read the merge request again to verify the changes. Return its URL and report any incomplete operations or failed checks.

## Examples

* [Create a Merge Request](references/example-create-merge-request.md)
* [Review a Merge Request](references/example-review-merge-request.md)
* [Update a Merge Request](references/example-update-merge-request.md)

See the [GitLab CLI merge request reference](https://docs.gitlab.com/cli/mr/) for command options.
