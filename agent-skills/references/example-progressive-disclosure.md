# Move Examples and a Template Out of a Skill Body

A skill for incident reports has a 130-line `SKILL.md` with three worked examples and a starter report. Keep the steps for writing and reviewing a report in the main file. Move the reusable starter to `assets/` and the worked scenarios to `references/`.

```text
incident-reports/
├── SKILL.md
├── assets/
│   └── template-incident-report.md
└── references/
    ├── example-dependency-failure.md
    ├── example-partial-outage.md
    └── example-recovery-update.md
```

Link each file where it is used. Confirm that `SKILL.md` has fewer than 100 lines and that each link resolves.
