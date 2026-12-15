# Summarize Open Bugs

List the matching issues, check whether the list reached the limit, and read relevant discussions before reporting status and blockers.

```sh
gh issue list --repo OWNER/REPO --state open --label bug --limit 100 \
  --json number,title,url,assignees,updatedAt
gh issue view 42 --repo OWNER/REPO --json title,body,state,comments,url
```
