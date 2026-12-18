# Create a Merge Request

Assume `feature/config-reload` is checked out and pushed to `GROUP/PROJECT`. Review the diff and prepare `mr.md` with a summary and test results. Replace `123` with the number GitLab returns and verify the new merge request.

```sh
git diff origin/main...HEAD
glab mr create --repo GROUP/PROJECT --source-branch feature/config-reload --target-branch main \
  --title 'Document configuration reload' --description-file mr.md --yes
glab mr view 123 --repo GROUP/PROJECT
```
