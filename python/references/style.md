# Python Code Style

## Core Style

Prefer simple, direct code over abstraction for its own sake.

* Keep functions focused on one clear responsibility.
* Use descriptive variable and function names rather than abbreviations. Conventional short package and module names such as `cmd` are an exception.
* Prefer guard clauses when they reduce nesting.
* Avoid new classes, wrappers, factories, compatibility layers, dependencies, and configuration options unless they solve a concrete requirement.
* Keep orchestration code easy to read from top to bottom.
* Preserve asynchronous behavior in asynchronous code.
* Use framework-native patterns instead of recreating functionality manually.
* Keep side effects visible and close to the code that initiates them.

## Package and Module Names

Prefer conventional short package and module names such as `cmd` rather than `command`. Preserve existing names and public interfaces when modifying a repository. Do not rename unrelated packages or modules to enforce this preference.

## Imports

Group imports in this order and separate groups with one blank line:

```python
# Standard library imports.

# Third party imports.

# Local imports.
```

Include only groups that are present. Prefer direct imports of the symbols actually used. Remove unused imports.

Do not reorganize an existing file solely to add import headings when that would create unrelated churn, but use this convention in new modules and when materially editing the import section.

## Comments

Write comments as complete sentences ending with periods.

Comments should explain intent, lifecycle, constraints, or a non-obvious choice. Do not narrate obvious syntax.

Good:

```python
# Register tools after applying the configured policy.
```

Avoid:

```python
# Loop through tools.
```

Short section comments are appropriate for lifecycle-oriented modules, such as:

```python
# Get environment variables.
# Init the API.
# Register tools with the server.
# Start the server.
```

Use them only when they improve scanability.

## Docstrings

Use concise docstrings for public modules, classes, functions, methods, tools, routes, and non-obvious helpers.

Prefer this structure when the sections are useful:

```python
def load_record(path: str) -> dict[str, str]:
    """Load a record from a JSON file.

    Args:
        path: Path to the JSON file.

    Returns:
        The parsed record.

    Raises:
        RecordError: If the record cannot be loaded.
    """
```

Do not repeat information that is already obvious from a good name, signature, and type annotations.

## Strings, Formatting, and Layout

Unless repository tooling says otherwise:

* Use four-space indentation.
* Use double-quoted strings.
* Use f-strings for interpolation.
* Use trailing commas in multiline calls, collections, and signatures.
* Keep multiline calls vertically readable.
* Follow PEP 8-compatible line lengths.
* Separate top-level definitions with two blank lines.

Let the configured formatter decide final whitespace.
