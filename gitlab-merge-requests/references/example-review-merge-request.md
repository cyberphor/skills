# Review a Merge Request

Review the description, discussions, and diff for `GROUP/PROJECT!123`. Check the pipeline and commit in the JSON output. If you cannot verify the pipeline for the reviewed commit, report that gap. Cite files and lines for each finding.

```sh
glab mr view 123 --repo GROUP/PROJECT --comments
glab mr diff 123 --repo GROUP/PROJECT
glab mr view 123 --repo GROUP/PROJECT --output json
```
