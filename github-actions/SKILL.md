---
name: github-actions
description: Reads GitHub Actions workflow evidence and updates the affected repository with an approved fix. Use when asked to read or fix a failed GitHub Actions workflow run.
compatibility: Requires internet access and an authenticated GitHub CLI (gh) with sufficient permissions for the requested operations. Make (make) is required only for Makefile targets.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

Check that the GitHub CLI (`gh`) is installed. If it is missing, report the missing prerequisite and stop.

## Investigate the Failure

1. Locate the repository locally. Check your current working directory and the the user's home directory. Be cognizant of the URL provided. For example, if the URL includes `github.com/organization/repo`, look for `~/organization/repo`. If you can't find the repository, clone it using `gh`. 
2. Change your working directory to the repository.
3. Use `gh` to inspect the specified workflow run and its logs.
   If no run was specified, identify the most recent failed workflow run.
4. Determine the root cause.
5. Check for an existing branch or pull request that addresses it. Inspect maintainer feedback when a pull request exists, but do not comment or change its branch.
6. Keep investigation read-only with respect to the repository and GitHub. Do not implement changes, create or switch branches, commit, push, comment, dispatch workflows, or create a pull request during this phase.

## Propose Remediation Options

Present concrete remediation options supported by the evidence. For each option, explain the files or workflow behavior it would change, expected benefit, risks, and verification approach. Recommend the smallest option that addresses the root cause and account for any maintainer feedback.

If CI is needed for verification, identify the workflow and include the exact publishing actions needed to trigger it in the option.

A general request to investigate a failure does not authorize changes. For requests limited to analysis or recommendations, report your findings and stop.

A direct request to fix or resolve a failure authorizes you to select and implement the smallest effective repair. If the user specifies a repair, implement only that repair. Respect any limits the user sets.

If authorization is unclear, ask the user to select an option and approve implementation before making changes.

## Execute the Approved Option

Implement only the authorized repair. Use an existing branch or pull request only when the user approves that route. If maintainer feedback is unclear, report the ambiguity and request user direction before posting a GitHub comment or changing code.

**Verifying Changes**

1. Run the relevant Makefile targets to verify the repair and any requested feedback. If the repository has no Makefile, use the verification procedures in its documentation or the affected workflow. If you cannot identify a verification procedure, report the limitation and stop work on the affected repair.
2. If a local check runs and detects a problem with the code or workflow, report the failure and stop before committing.
3. If an environment issue prevents a check from running, complete the relevant checks that can run locally. Record the blocked target and the reason, such as a sandbox that cannot access Docker. Check whether GitHub Actions can run the blocked checks for the proposed branch or pull request. If the available local checks pass and CI can run the blocked checks, proceed to "Publishing Changes" with verification pending. If CI cannot run them, report the blocker and stop before committing.
4. If all relevant local checks pass, go to "Publishing Changes."

**Publishing Changes**

Commit or publish changes only within the scope of the user's request.

* A request to fix a failure alone authorizes local edits only.
* A request to commit authorizes a local commit.
* A request to push authorizes creating a branch if needed, committing the repair, and pushing the branch.
* A request to open a pull request also authorizes the steps needed to publish its branch.

Obtain separate authorization before merging a pull request, posting comments, or manually dispatching workflows.

When opening a pull request, use the [PR Template](assets/template-pull-request.md) for its body. If CI verification is pending, state that in the description.

When CI verification is pending, request approval for any additional publishing actions needed to trigger the checks. Use the approved push, pull request, or workflow dispatch to trigger them. Use `gh` to find and monitor the run for the pushed commit. Inspect the jobs to confirm the blocked checks ran. Report the local and CI results with the run link. If a check fails, inspect and report the failure. If the run cannot start or a required check is skipped, report that verification remains incomplete.

If you used an existing pull request, comment with a summary of the changes and verification results only when approved.

**Examples**

* [Local Checks Pass](references/example-local-checks-pass.md)
* [Verify in CI](references/example-verify-in-ci.md)
* [Local Integration Test Fails](references/example-local-integration-test-fails.md)

## Error Handling

If authentication fails or permissions are insufficient, report the error and stop work on the affected operation.
