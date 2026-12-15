# Go CLI Commands with Cobra

Use Cobra for command-line tools instead of manually registering and parsing flags. Cobra is the preferred exception to the standard-library dependency default.

Structure one subpackage per command group, each with a `cmd.go` declaring the parent command and registering child commands in `init()`, plus one file per leaf command.

Per leaf command file:

* A package-level `var (...)` block for flag-backed variables, named `<resource><FlagName>` in camelCase.
* A second `var (...)` block declaring the `*cobra.Command` (`Use`, `Short`, `RunE`).
* The `RunE` function named after the command (e.g. `getSystems`).
* An `init()` that registers only that command's flags — subcommand registration belongs in the group's `cmd.go`.
