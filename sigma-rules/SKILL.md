---
name: sigma-rules
description: Writes, reviews, and validates YAML detection rules, correlation rules, and filters using the SigmaHQ specification. Use when asked to create, update, review, validate, or convert Sigma rules.
compatibility: Use a local copy of the SigmaHQ specification or access it online. Conversion requires a compatible backend and any pipeline required by the target. Behavior tests require representative log data.
metadata:
  author: Victor Fernandez III
---

# How to Write and Review Sigma Rules

Use the [SigmaHQ specification](https://github.com/SigmaHQ/sigma-specification) for Sigma rule syntax and behavior. If the project pins a specification version, use that version. When contributing to the SigmaHQ rule repository, apply its [rule conventions](https://github.com/SigmaHQ/sigma-specification/blob/main/sigmahq/sigmahq-rule-convention.md).

## Detection Rules

1. Identify the activity to detect and the events that show it. Inspect representative events to confirm the source, field names, and values.
2. Set `logsource` with the applicable `category`, `product`, or `service`. Check the [Sigma taxonomy](https://github.com/SigmaHQ/sigma-specification/blob/main/specification/sigma-appendix-taxonomy.md) for shared log source and field names. Document required audit settings in `logsource.definition` and verify them in the target environment.
3. Add a `title` and a `detection` section with a `condition`. Use named selections to express the match. Map fields combine with AND. List items combine with OR by default. Use parentheses to make mixed `and` and `or` conditions clear. Check the [rule specification](https://github.com/SigmaHQ/sigma-specification/blob/main/specification/sigma-rules-specification.md) and [modifier appendix](https://github.com/SigmaHQ/sigma-specification/blob/main/specification/sigma-appendix-modifiers.md) for wildcard escapes, modifier order, and value types.
4. Add metadata supported by the evidence and project conventions, such as `status`, `level`, `references`, and `falsepositives`. Use a UUIDv4 when assigning an `id`. Preserve the `id` for minor edits. For a substantial logic change, check the specification's guidance on `id` and `related`.

Use UTF-8, LF line endings, and four spaces for YAML indentation. Single-quote string match values and leave numbers unquoted. Preserve the field name casing from the rule taxonomy.

## Correlation Rules

Use a [correlation rule](https://github.com/SigmaHQ/sigma-specification/blob/main/specification/sigma-correlation-rules-specification.md) when the detection depends on relationships between events. Choose the correlation type for the behavior. Reference each rule by `id` or `name` and provide those rules at conversion. Set the grouping fields, time window, and condition as required by that type. Check that the backend supports the type and preserves the grouping, time window, and event order where applicable.

## Filters

Use a selection in the detection rule for an exception specific to that rule. Use a [Sigma filter](https://github.com/SigmaHQ/sigma-specification/blob/main/specification/sigma-filters-specification.md) to maintain an environment-specific exception independently. Identify the affected rules and log source. Use `condition: not selection` to exclude the events that match `selection`. Test that similar events outside the exception still match the detection rule.

## Validation

1. Parse the YAML and validate each document against its [SigmaHQ JSON schema](https://github.com/SigmaHQ/sigma-specification/tree/main/json-schema). Run the project's Sigma checks if available.
2. If a target is known, convert with the target backend and its required field and log source mappings. Use the project's converter or the [Sigma CLI](https://github.com/SigmaHQ/sigma-cli). Review conversion warnings. Inspect the query for changed logic, missing log source constraints, and unmapped fields.
3. Test the query with representative matching and nonmatching events. Include events affected by exceptions. For correlations, test the threshold, grouping, and time boundaries. Report which checks ran and which still need the target backend or data.

## Examples

* [Detect a Windows Registry Editor launch](references/example-registry-editor-launch.md)
* [Correlate repeated Windows sign-in failures](references/example-repeated-sign-in-failures.md)
* [Filter approved Registry Editor maintenance](references/example-registry-editor-maintenance-filter.md)
