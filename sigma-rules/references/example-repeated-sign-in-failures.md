# Correlate Repeated Windows Sign-In Failures

Use Windows Security event `4625` and confirm the target account and domain fields in the collected events. [Microsoft event 4625 reference](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/auditing/event-4625).

Save both YAML documents in `mr_win_repeated_sign_in_failures.yml`. The first document selects failures. The second counts them by target domain and username.

```yaml
title: Windows Sign-In Failure
name: windows_sign_in_failure
logsource:
    product: windows
    service: security
detection:
    selection:
        EventID: 4625
    condition: selection
---
title: Repeated Windows Sign-In Failures for One Account
id: b227d3a9-564f-42d6-ab71-ea83e91411c1
status: experimental
description: Detects five or more Windows sign-in failures for the same account within ten minutes.
correlation:
    type: event_count
    rules:
        - windows_sign_in_failure
    group-by:
        - TargetDomainName
        - TargetUserName
    timespan: 10m
    condition:
        gte: 5
falsepositives:
    - Services that retry using an expired credential
level: low
```

Expect a match for five failures in ten minutes for one account. Expect no match for four failures, or for five failures split between accounts that each remain below the threshold.

Test a sequence that spans a backend time bucket boundary. The Splunk conversion uses fixed buckets with `bin _time span=10m`. Five failures that straddle a bucket boundary can fall below the threshold in each bucket.
