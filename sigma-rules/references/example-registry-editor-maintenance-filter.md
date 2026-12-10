# Filter Approved Registry Editor Maintenance

Apply this example filter to the [Registry Editor detection rule](example-registry-editor-launch.md). The example assumes that an approved maintenance program starts Registry Editor under a dedicated support account. Confirm `ParentImage` and `User` in the process creation events before applying a similar exception.

Save the filter as `mf_win_registry_editor_maintenance.yml`. With Sigma CLI, pass its path with `sigma convert --filter`. [Sigma CLI filter usage](https://sigmahq.io/docs/meta/filters).

```yaml
title: Approved Registry Editor Maintenance
id: 700b7c31-5eb8-4e70-abc5-fcd4f336a341
description: Excludes Registry Editor launches by the approved maintenance program under the support account.
logsource:
    category: process_creation
    product: windows
filter:
    rules:
        - 17ceb3ca-39f0-49ca-9b50-724bc930df38
    selection:
        ParentImage: 'C:\Program Files\Example\Support\maintenance.exe'
        User: 'EXAMPLE\svc_support'
    condition: not selection
```

Expect the filter to suppress the match when both fields match. Confirm that the detection still matches when the same account launches Registry Editor from a different parent process.
