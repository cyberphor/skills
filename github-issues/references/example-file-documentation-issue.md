# File a Documentation Issue

After checking for duplicates, prepare a temporary `issue.md` using the repository template. Submit it when the user asks to file the issue and verify the returned URL.

```sh
gh issue create --repo OWNER/REPO --title 'Document the configuration reload command' \
  --body-file issue.md
```
