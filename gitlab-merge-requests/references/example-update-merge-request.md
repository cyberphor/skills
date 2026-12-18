# Update a Merge Request

When asked to change merge request metadata, preserve unrelated content. Update the requested field, then read the merge request back using its explicit ID to verify the result.

```sh
glab mr update 123 --repo GROUP/PROJECT --title 'Clarify configuration reload docs'
glab mr view 123 --repo GROUP/PROJECT
```
