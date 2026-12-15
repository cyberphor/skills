# Go Makefiles

Read and apply `makefile` from the active skill catalog or [sibling skill](../../makefile/SKILL.md) when creating or modifying a Makefile. Reuse it if already loaded.

Include a root `Makefile` when creating a Go project. When changing a project, reuse its existing Makefile and align affected tasks with the `makefile` skill. Keep the `build` target name and prefer `go install -ldflags="-s -w" .` instead of `go build` for programs whose main package is in the module root. Use the actual main-package path when it lives elsewhere. Preserve required linker flags and artifact output contracts when installation would not satisfy them. Omit `run` targets and `go run` recipes by default. Expose applicable routine tasks such as `build`, `test`, `check`, and `format` using the repository's required tools. Include only tasks that apply to the project. Standalone snippets do not require a Makefile.
