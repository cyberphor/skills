# Detect a Windows Registry Editor Launch

Use Windows process creation events with `Image` mapped to the full executable path. Save the rule as `proc_creation_win_registry_editor_launch.yml`.

```yaml
title: Windows Registry Editor Launch
id: 17ceb3ca-39f0-49ca-9b50-724bc930df38
status: experimental
description: Detects the launch of Windows Registry Editor by executable name.
logsource:
    category: process_creation
    product: windows
detection:
    selection:
        Image|endswith: '\regedit.exe'
    condition: selection
falsepositives:
    - Approved registry maintenance
level: informational
```

Expect a match for `C:\Windows\regedit.exe`. Expect no match for `C:\Windows\regedit.exe.bak` or a different executable with `regedit.exe` only in its command line.
