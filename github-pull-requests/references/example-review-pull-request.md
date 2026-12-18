# Review a Pull Request

Inspect the pull request description, changed files, and relevant discussion. Review the diff for correctness and report findings with file and line references.

```sh
gh pr view 123 --repo OWNER/REPO --json title,body,state,url,headRefOid,comments,reviews
gh pr diff 123 --repo OWNER/REPO
gh pr checks 123 --repo OWNER/REPO
```
