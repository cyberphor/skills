# Create a Go review agent

A repository needs a project-scoped agent that reviews error handling and package boundaries in Go changes. Start in the repository root with the `go` skill installed.

```sh
agentfactory --name go-reviewer --description 'Reviews Go changes for error handling and package boundaries.' --skill go
```

Open `.codex/agents/go-reviewer.toml`. Confirm the identifier and description match the requested role and the developer instructions use the installed Go skill.
