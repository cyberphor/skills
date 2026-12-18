# Create a Pull Request

Assume the current branch is `feature/config-reload` and its commits are already on GitHub. Review the diff and prepare `pr.md` with a summary and verification notes. Use the returned URL to verify the pull request.

```sh
git diff origin/main...HEAD
pr_url=$(gh pr create --repo OWNER/REPO --base main --head feature/config-reload \
  --title 'Document configuration reload' --body-file pr.md)
gh pr view "$pr_url" --json title,body,url,baseRefName,headRefName,isDraft
```
