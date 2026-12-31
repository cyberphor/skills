# Changelog

## [0.1.15] - 2026-12-31
### Updated
* Updated `dockerfiles` skill based on deathlabs evaluations performed using deathlabs' `review-dockerfiles` benchmark (0.3.0)

## [0.1.14] - 2026-12-22
### Added
* Added the `hadolint` skill for linting Dockerfiles with a default severity of `warning`
* Added the `marp` skill with a starter deck and instructions for HTML, PDF, PowerPoint, and image exports
* Added the `sboms` and `syft` skills for creating and updating software bills of materials (SBOMs) with CycloneDX JSON as the default format
* Added the `trufflehog` skill for detecting credentials and failing scans on any finding

### Changed
* Expanded `adr` to cover reviews and proposed corrections
* Replaced report triage in `clamav`, `grype`, and `semgrep` with prerequisite checks and scan failure criteria
* Updated `dockerfiles` to limit base images to Alpine, BusyBox, and Debian and require numeric user IDs and `EXPOSE` for listening services
* Updated `dockerfiles` to prohibit comments and allow only explicitly requested OCI-defined labels and annotations
* Updated `dockerfiles` to require Hadolint checks and scans with ClamAV, Grype, Semgrep, and TruffleHog
* Updated `grype` to scan only SBOMs, create one when needed, and use `medium` as the default severity
* Updated `semgrep` to use `auto` as the default configuration
* Renamed `makefile` to `makefiles`

### Removed
* Removed build and runtime verification guidance from `dockerfiles`
* Removed 12 examples from `clamav`, `dockerfiles`, `grype`, and `semgrep`

## [0.1.13] - 2026-12-20
### Changed
* Added a glossary to `security-findings`

### Removed
* Removed `vics-glossary`

## [0.1.12] - 2026-12-20
### Added
* Added the `security-findings` skill with evidence-based creation, review, and update guidance

### Changed
* Removed deletion guidance from `openvex` and `security-findings`

## [0.1.11] - 2026-12-20
### Added
* Added authoring and review guidance to the `openvex` skill
* Added the `journal-articles` skill with one folder per article for the Markdown manuscript and LaTeX template, including the Cyber Defense Review template
* Added `system-definitions`, `metric-definitions`, `baselines`, `benchmarks`, `success-standards`, `empirical-studies`, `evaluation-protocols`, and `evaluation-results` with worked examples for search, checkout, and builds
* Added the `codex-subagents` skill with steps to install and run `agentfactory`
* Added the `agentfactory` Cargo package and Makefile to build and install the project-scoped Codex agent generator
* Listed the commands required by `codex-subagents` in alphabetical order
* Added the `keep-a-glossary` skill for resolving domain terms and maintaining glossaries across repository contexts
* Added a script to `keep-a-glossary` that inserts terms into `GLOSSARY.md` in alphabetical order
* Added the `vics-glossary` skill with Vic's personal definitions in alphabetical order and cross-references between terms, including OSCAL terms
* Added `domain-aggregates`, `first-principles`, and `state-machines`, each with a Markdown generator and three worked examples
* Added definitions for aggregates and state machines
* Added a process for testing proposed first principles with the user before recording them
* Added the `sigma-rules` skill for writing, reviewing, and validating SigmaHQ rules, correlations, and filters
* Added `grype`, `semgrep`, `clamav`, and `owasp-zap` skills for triaging existing scan results
* Added the `mermaid-diagrams` skill for writing and checking Mermaid diagrams
* Added the `loki` skill for querying and triaging logs with LogQL
* Added the `zensical` skill with Finch-style User Guide and Developer Guide navigation
* Added the `shell-scripts` skill for writing, reviewing, and validating POSIX shell scripts
* Added the `github-issues` skill for finding, summarizing, and managing GitHub issues
* Added the `github-pull-requests` skill for creating, reviewing, and updating GitHub pull requests
* Added the `gitlab-merge-requests` skill for creating, reviewing, and updating GitLab merge requests
* Added the `adr` skill and `adrfactory` to generate numbered records with questions under Decision, Context, Consequences, and Status. Output defaults to `.adr/` and accepts `--output-dir`.
* Named new ADR files with a four-digit number and a hyphenated title, such as `0001-source-storage.md`
* Added generated ADR examples for a container image, a pipeline, and a Terraform module
* Added `--output-file` to set the ADR filename. The default uses the next number and the decision title.
* Added worked examples to 19 skills and moved nine skills' inline examples into separate reference files

### Changed
* Updated `github-actions` to use the most recent failed workflow run only when the user specifies no run
* Clarified that direct requests to fix or resolve a failure authorize `github-actions` to select and implement a repair
* Clarified which steps `github-actions` can take when users request a commit, a push, or a pull request
* Updated `github-actions` to use repository documentation or workflow checks for verification when a repository has no Makefile
* Removed the personal access token requirement from `github-actions` and limited authentication and permission failures to the affected operation
* Split the `github-issues` guidance into separate sections for creating, reviewing, and updating issues
* Required separate answers about benefits, costs, and risk. ADR numbering now uses the `NNNN-title.md` filename format.
* Removed the `.adrfactory.lock` file from ADR creation while retaining automatic numbering
* Updated `agentfactory` to list the installed skills supplied through `--skill` in the generated developer instructions
* Sorted the skills listed in the generated developer instructions in alphabetical order
* Placed the `model` field above `developer_instructions` in files generated by `agentfactory`
* Renamed `write-agent-skill` to `agent-skills`
* Demonstrated `assets/` with GitHub issue templates and `references/` with MUI component examples in `agent-skills`
* Updated `agent-skills` with `ctffactory`, a Rust CLI that creates participant-facing CTF challenges in three steps
* Organized the `agent-skills` examples around prerequisites and numbered lifecycle steps
* Allowed one to three examples when creating a skill with `agent-skills` and documented when to use `references/` and `assets/`
* Renamed `write-text` to `technical-writing`
* Added a preference for bullets without end punctuation to `technical-writing` and applied it to the skill’s guidance
* Renamed `fix-github-workflow` to `github-actions` and `fix-gitlab-pipeline` to `gitlab-cicd`
* Updated `github-actions` to permit approved pushes for CI verification when the local environment blocks tests
* Renamed `write-dockerfile` to `dockerfiles`, `write-go-code` to `go`, `write-rust` to `rust`, and `write-python-code` to `python`
* Renamed `write-python-django` to `python-django` and `write-go-bubble-tea` to `go-bubbletea`
* Renamed `write-vex-statement` to `openvex` and focused it on authoring and validating OpenVEX documents
* Renamed `write-changelog` to `changelog` and `read-gitlab-work-items` to `gitlab-work-items`
* Renamed `review-unit-tests` to `unit-tests`
* Renamed `write-markdown-text` to `markdown`
* Renamed `write-docker-compose` to `docker-compose` and `write-makefile` to `makefile`
* Dropped the `fix-` prefix from `uds-core-k3d-deployment`, `uds-core-k8s-workload`, `vscode-web-access`, and `wsl-port-forwarding`
* Renamed the `first-principles` generator to `first_principles.py`
* Removed `bill` terminology from `domain-aggregates` and renamed its generator to `domain_aggregates.py`
* Removed `bill` terminology from `state-machines` and renamed its generator to `state_machines.py`
* Updated skill references to use the new names, including `technical-writing`
* Renamed `reference/` to `references/` and updated example links in `go`, `makefile`, `markdown`, `python`, `python-django`, `vscode-web-access`, and `wsl-port-forwarding`
* Documented tool and access requirements in the `compatibility` fields of 12 skills
* Moved detailed Go and Python guidance into reference files to keep both skill files under 100 lines
* Replaced the domain aggregate, first principles, state machine, and glossary Python tools with Rust CLIs
* Renamed `keep-a-glossary` to `glossary` and its template to `template-glossary.md`
* Formatted the Loki query examples as fenced code blocks
* Consolidated the `shell-scripts` guidance into one bulleted list
* Formatted `agent-skills` guidance as bullets without ending periods

### Removed
* Removed standalone top-level titles from 14 skill files
* Removed the `agents-readme` skill and its `agents-readme-factory` command
* Removed the `domain-modeling` skill
* Removed the `github-actions-workflow` skill, published as `write-github-actions-workflow` in 0.1.10
* Removed the top-level `How to` headings from 24 skills

## [0.1.10] - 2026-12-03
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

[0.1.14]: https://github.com/cyberphor/skills/releases/tag/0.1.14
[0.1.13]: https://github.com/cyberphor/skills/releases/tag/0.1.13
[0.1.12]: https://github.com/cyberphor/skills/releases/tag/0.1.12
[0.1.11]: https://github.com/cyberphor/skills/releases/tag/0.1.11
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
