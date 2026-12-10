---
name: keep-a-changelog
description: Writes or updates repository changelogs in the preferred style. Use when asked to create or update a changelog or when repository changes require a changelog entry.
metadata:
  author: Victor Fernandez III
---

# How to Keep a Changelog

1. Identify the checked-out commit.
2. Identify the latest tag in the checked-out commit's history. 
3. Review the changes between that tag and the checked-out commit.
4. Review untracked files, unstaged changes to tracked files, and staged changes.
5. Review the existing changelog to determine the next planned release.
6. Review the [changelog format](references/format.md). Add or update entries using the [`technical-writing`](../technical-writing/SKILL.md) skill.
7. When finalizing a release, link the version in its heading. Define the release URL as a reference at the end of the changelog.
