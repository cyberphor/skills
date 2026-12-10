"""Read a JSON array of aggregates from standard input and write Markdown."""

# Standard library imports.
from argparse import ArgumentParser
from json import load
from sys import stdin


def read_text(value: object, field: str) -> str:
    """Require nonempty text on a single line."""
    if not isinstance(value, str) or len(value.strip().splitlines()) != 1:
        raise ValueError(f"{field} must be nonempty single-line text")
    return value.strip()


def bullets(entries: object, field: str) -> list[str]:
    """Format a list of single-line entries."""
    if not isinstance(entries, list):
        raise TypeError(f"{field} must be a list")
    return [f"* {read_text(entry, field)}" for entry in entries]


def render(aggregates: object) -> str:
    """Render the root, ownership, and invariants for each aggregate."""
    if not isinstance(aggregates, list):
        raise TypeError("expected a JSON array of aggregates")

    lines = ["# Aggregates"]
    for index, aggregate in enumerate(aggregates, start=1):
        if not isinstance(aggregate, dict):
            raise TypeError(f"aggregate {index} must be an object")

        name = read_text(aggregate.get("name"), f"aggregate {index} name")
        root = read_text(aggregate.get("root"), f"{name} root")
        owned = bullets(aggregate.get("owns"), f"{name} owns")
        invariants = bullets(aggregate.get("invariants"), f"{name} invariants")

        lines.extend(["", f"## {name}", "", f"**Root** {root}"])
        if owned:
            lines.extend(["", "### Owned Objects", "", *owned])
        lines.extend(["", "### Invariants", "", *invariants])

    return "\n".join(lines).rstrip() + "\n"


def main() -> None:
    """Read and render the aggregates."""
    parser = ArgumentParser(description=__doc__)
    parser.parse_args()

    try:
        markdown = render(load(stdin))
    except (TypeError, ValueError) as error:
        parser.error(str(error))
    print(markdown, end="")


if __name__ == "__main__":
    main()
