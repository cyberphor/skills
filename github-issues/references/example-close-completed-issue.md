# Close a Completed Issue

Confirm the issue number and the completion evidence, close it as requested, and verify the result.

```sh
gh issue close 42 --repo OWNER/REPO --reason completed
gh issue view 42 --repo OWNER/REPO --json state,url
```
