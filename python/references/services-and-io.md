# Python Services and I/O

## Filesystem and Serialization

Prefer `pathlib.Path` for filesystem work.

* Specify text encodings explicitly.
* Create parent directories only when the operation is expected to create output.
* Use standard-library serializers when they are sufficient.
* Keep parsing and serialization logic separate from orchestration when either becomes non-trivial.
* Validate file type, existence, or schema when failure would otherwise be ambiguous.

## Async and HTTP

Use asynchronous libraries consistently inside asynchronous workflows.

* Reuse an async client when lifecycle and scope make that practical. Otherwise use a clearly scoped context manager.
* Call `raise_for_status()` before consuming successful response data.
* Use explicit request parameters and headers.
* Use reasonable timeouts unless the surrounding framework manages them.
* Do not disable TLS verification except when the user explicitly requires it for a controlled environment and the security tradeoff is understood.
* Let transport errors propagate unless the caller needs a domain-specific error.

## Entrypoints and Service Modules

Prefer a small `main() -> None` function for executable modules.

Keep startup code focused on:

1. Reading and validating configuration.
2. Constructing framework or service objects.
3. Registering routes, tools, handlers, or dependencies.
4. Starting the process.

Use the standard entrypoint guard:

```python
if __name__ == "__main__":
    main()
```

Avoid performing complex startup work merely by importing a module unless the framework or repository intentionally uses that pattern.
