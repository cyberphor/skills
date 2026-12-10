"""Read a principles bill as JSON from standard input and write Markdown."""

# Standard library imports.
from argparse import ArgumentParser
from json import load
from sys import stdin


def bullets(entries: object, field: str) -> list[str]:
    """Format a list of single-line statements."""
    if not isinstance(entries, list):
        raise TypeError(f"{field} must be a list")

    lines = []
    for index, entry in enumerate(entries, start=1):
        if not isinstance(entry, str) or len(entry.strip().splitlines()) != 1:
            raise ValueError(f"{field} entry {index} must be nonempty single-line text")
        lines.append(f"* {entry.strip()}")
    return lines


def render(bill: object) -> str:
    """Render the principles and open questions as separate sections."""
    if not isinstance(bill, dict):
        raise TypeError("expected a JSON object with a principles list")

    lines = ["# Principles"]
    principles = bullets(bill.get("principles"), "principles")
    questions = bullets(bill.get("open_questions", []), "open_questions")
    if principles:
        lines.extend(["", *principles])
    if questions:
        lines.extend(["", "## Open Questions", "", *questions])
    return "\n".join(lines) + "\n"


def main() -> None:
    """Read and render the bill."""
    parser = ArgumentParser(description=__doc__)
    parser.parse_args()

    try:
        markdown = render(load(stdin))
    except (TypeError, ValueError) as error:
        parser.error(str(error))
    print(markdown, end="")


if __name__ == "__main__":
    main()
