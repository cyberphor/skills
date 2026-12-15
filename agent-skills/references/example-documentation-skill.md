# Create a Documentation Skill

A user asks for a skill to maintain service runbooks. Name the skill for its subject. Describe what it does and when to use it. Editing a runbook uses the project files, while verifying a command may require project tooling.

```yaml
---
name: service-runbooks
description: Maintains service runbooks. Use when asked to create or update service runbooks.
compatibility: Requires access to the project runbooks. Running verification commands requires the project's tools and authorized environment.
---
```

Keep the workflow in `SKILL.md`. Add separate examples under `references/` for a restart procedure, a recovery procedure, and an escalation update.
