# Set a review agent's reasoning effort

A maintainer asks for a project-scoped unit test reviewer with medium reasoning effort. Generate the configuration from the root of that repository.

```sh
agentfactory --name test-reviewer --description 'Reviews tests for meaningful assertions and missing boundaries.' --skill unit-tests --model-reasoning-effort medium
```

Check `.codex/agents/test-reviewer.toml` for `model_reasoning_effort = "medium"` and instructions to apply the installed `unit-tests` skill. Give the agent a small review task, such as assessing the assertions for one function.
