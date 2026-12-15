# Give a documentation agent two skills

A project needs an agent that revises README sections and follows the project's Markdown conventions. Confirm that both requested skills are installed before generating the configuration.

```sh
agentfactory --name docs-editor --description 'Revises project documentation.' --skill technical-writing --skill markdown
```

Read the generated `.codex/agents/docs-editor.toml`. Both skill names should appear in the developer instructions. Try a single README section and verify the agent preserves its facts while correcting presentation.
