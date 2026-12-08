# Changelog

## 0.1.11
### Added
* Added the `keep-a-glossary` skill for resolving domain terms and maintaining glossaries across repository contexts
* Added a script to `keep-a-glossary` that inserts terms into `GLOSSARY.md` in alphabetical order
* Added the `vics-glossary` skill with Vic's personal definitions in alphabetical order and cross-references between terms, including OSCAL terms
* Added Markdown generators and three worked examples for each of `enumerate-aggregates`, `enumerate-principles`, and `enumerate-state-machines`
* Added definitions for aggregates and state machines
* Added a process for testing proposed first principles with the user before recording them

### Changed
* Renamed `write-agent-skill` to `make-an-agent-skill` and allowed skill names to start with other action verbs
* Required three examples when creating a skill with `make-an-agent-skill` and documented when to use `references/` and `assets/`
* Standardized Python script filenames on underscores

### Removed
* Removed the `domain-modeling` skill

## [0.1.10]
### Added
* Added the `fix-wsl-port-forwarding` skill for restoring Windows localhost access to services in WSL
* Added the `fix-vscode-web-access` skill for opening a local VS Code workspace in a browser

### Changed
* Set the author metadata to Victor Fernandez III across all skills and kept Matt Pocock’s original credit in `domain-modeling`
* Added release link instructions to `write-changelog` and placed the Keep a Changelog 1.1.0 link in `references/format.md`
* Updated `write-agent-skill` to require unindented code fences in skills and their Markdown references
* Updated `domain-modeling` to follow Finch’s glossary format and moved the format guide into `references/`

## [0.1.9] - 2026-11-18
### Added
* Added the `domain-modeling` skill for developing domain terminology, glossaries, and architecture decision records

## [0.1.8] - 2026-10-22
### Added
* Added the `fix-uds-core-k3d-deployment` skill for checking inotify limits, CoreDNS `NodeHosts`, and WSL versions
* Added the `write-text` skill

### Changed
* Renamed the GitHub workflow, Kubernetes workload, UDS Core deployment, Go Bubble Tea, and Python Django skills to remove obsolete prefixes and filler words
* Standardized every skill around `fix`, `read`, or `write` action-first names, two-sentence lifecycle descriptions, grammatically natural how-to titles, and conforming example and template names

### Removed
* Removed the `fix-kubernetes-workload` skill
* Removed the `fix-uds-core-deployment` skill

## [0.1.7] - 2026-10-16
### Added
* Added the `write-agent-skill` and `write-text-in-markdown` skills, including a complete Markdown document example
* Added a CI workflow that validates every skill on pushes, manual runs, and a daily schedule, with its status shown in the README

### Updated
* Normalized all skill names under the `read-*`, `write-*`, and `resolve-*` prefixes
* Updated every skill to follow the current authoring conventions for how-to titles, frontmatter, compatibility requirements, and Markdown structure
* Split and renamed bundled examples into individual `reference/example-*` files
* Simplified the README to focus on the repository description and CI status

### Removed
* Removed the README skill table and relationship graph

## [0.1.6] - 2026-10-14
### Added
- Added `dockerfiles`, `docker-compose`, `vex`, and `troubleshooting-kubernetes` skills
- Added `python-django` and `go-bubbletea` skills
- Added the `github-actions` skill
- Added a README graph of skill relationships and a table linking every skill
- Added the `resolve-github-workflow-failure` skill

### Updated
- Updated `python-django` with the Nostromo memory API example, adapting Django Ninja patterns from Kaiju and Squidfall with owner-scoped queries, constrained upserts, and readable source links
- Updated the publish workflow to install uv and validate skills before packaging and publishing
- Updated the Makefile to validate skills with `skills-ref` through uv before packaging
- Updated `skill-writing` with Agent Skills format, authoring, description evaluation, pop culture example naming, and readable source-link guidance that preserves attribution, and audited all skills to clarify discovery, shared guidance, and verification
- Updated the `go` and `makefiles` skills to prefer Go install builds and omit Go run targets by default, and the `python` and `makefiles` skills to prefer uv for Python workflows

### Removed
- Removed the `skill-writing` skill

## [0.1.5] - 2026-10-05
### Added
- Added examples to the `go` skill
- Added Go and multi-container project references to the `makefiles` skill
- Added the `changelog` skill and repository changelog maintenance instructions

### Updated
- Updated and applied the `writing-style` skill to all skills (no semi-colons, use `preferred` instead of `house`, etc.)
- Updated the `go`, `python`, and `makefiles` skills to apply preferences incrementally to touched code and directly related changes
- Updated the `makefiles` skill to invoke tools by their names and prefer Go install builds with explicit dependency updates
- Updated the `changelog` skill to use [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) as its primary format guidance and accumulate changes in the current planned release section

## [0.1.4] - 2026-10-04
### Added
- Added `makefiles` skill

## [0.1.3] - 2026-10-04
### Added
- Added `skill-writing` skill
- Added `writing-style` skill

### Changed
- Updated `go` skill to use `writing-style` skill
- Updated `python` skill use `writing-style` skill

## [0.1.2] - 2026-10-04
### Changed
- Renamed named used inside `write-go` skill file to `go`
- Renamed named used inside `write-python` skill file to `python`

## [0.1.1] - 2026-10-04
### Added
- Added `python` skill

### Changed
- Renamed `write-go` skill to `go`

## [0.1.0] - 2026-10-04
### Added
- Added `write-go` skill

[0.1.10]: https://github.com/cyberphor/skills/releases/tag/0.1.10
[0.1.9]: https://github.com/cyberphor/skills/releases/tag/0.1.9
[0.1.8]: https://github.com/cyberphor/skills/releases/tag/0.1.8
[0.1.7]: https://github.com/cyberphor/skills/releases/tag/0.1.7
[0.1.6]: https://github.com/cyberphor/skills/releases/tag/0.1.6
[0.1.5]: https://github.com/cyberphor/skills/releases/tag/0.1.5
[0.1.4]: https://github.com/cyberphor/skills/releases/tag/0.1.4
[0.1.3]: https://github.com/cyberphor/skills/releases/tag/0.1.3
[0.1.2]: https://github.com/cyberphor/skills/releases/tag/0.1.2
[0.1.1]: https://github.com/cyberphor/skills/releases/tag/0.1.1
[0.1.0]: https://github.com/cyberphor/skills/releases/tag/0.1.0
