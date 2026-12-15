# Python Program Structure

## Constants and Configuration

Place module-level constants after imports. When the surrounding project uses section headings, label the block:

```python
# Constants.
```

Use uppercase names for true module-level constants.

For environment-based configuration:

* Use `environ["NAME"]` when the value is required.
* Use `getenv("NAME", default)` when a default is intentional.
* Convert environment strings to their required types explicitly.
* Fail early with a clear error when startup cannot continue without a required setting.
* Do not embed secrets, credentials, or environment-specific endpoints in source code.
* Prefer configuration at startup or construction boundaries rather than scattering environment reads through business logic.

## Types

Use modern Python type syntax.

* Add parameter and return types to public functions and non-trivial helpers.
* Prefer built-in generics such as `list[str]`, `dict[str, str]`, and `tuple[str, ...]`.
* Prefer unions such as `str | None`.
* Use `TypedDict`, dataclasses, Pydantic models, or framework schemas when structured data has a stable shape.
* Use `Any` only when the boundary is genuinely dynamic.
* Do not add complex typing that makes straightforward code harder to read.

## Functions and Control Flow

Write functions so their behavior is apparent without tracing unnecessary layers.

* Validate assumptions near the boundary.
* Raise a specific exception when callers need to distinguish a domain failure.
* Chain exceptions with `raise ... from exc` when translating a lower-level failure.
* Use `match` when dispatching across a small, explicit set of named modes and it is clearer than repeated conditionals.
* Use comprehensions when they remain immediately readable.
* Prefer explicit loops when they carry branching, error handling, or multiple side effects.
* Return structured data instead of encoding structure into strings unless a text interface specifically requires text.

## Error Messages

Make errors actionable.

* State what failed.
* Include the relevant value when safe and useful.
* Name the expected options for invalid enumerated input.
* Preserve the original exception as the cause when translating errors.
* Never include secrets or credentials in messages.
