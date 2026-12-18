# Update a Pull Request

When asked to change pull request metadata, preserve unrelated content. Update the requested field, then read the pull request back to verify the result.

```sh
gh pr edit 123 --repo OWNER/REPO --title 'Clarify configuration reload docs'
gh pr view 123 --repo OWNER/REPO --json title,body,url,state
```
