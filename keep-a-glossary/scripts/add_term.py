"""Insert a term into the GLOSSARY.md in the current directory."""

# Standard library imports.
from argparse import ArgumentParser
from fcntl import LOCK_EX, flock
from os import O_RDONLY, close
from os import open as open_fd
from pathlib import Path
from re import compile as compile_pattern
from stat import S_IMODE
from tempfile import TemporaryDirectory

TERM_HEADING = compile_pattern(r"^ {0,3}##[ \t]+(.+?)(?:[ \t]+#+)?[ \t]*$")
FENCE = compile_pattern(r"^ {0,3}(`{3,}|~{3,})(.*)$")


def term_headings(markdown: str) -> list[tuple[str, int]]:
    """Read term names and offsets outside fenced code blocks."""
    headings = []
    offset = 0
    opening_fence = ""

    for line in markdown.splitlines(keepends=True):
        fence = FENCE.match(line.rstrip("\r\n"))
        if fence:
            marker, suffix = fence.groups()
            if not opening_fence:
                opening_fence = marker
            elif marker.startswith(opening_fence) and not suffix.strip():
                opening_fence = ""
        elif not opening_fence:
            heading = TERM_HEADING.match(line.rstrip("\r\n"))
            if heading:
                headings.append((heading[1].strip(), offset))
        offset += len(line)

    if opening_fence:
        raise ValueError("close the glossary's fenced code block before adding a term")
    return headings


def insert_term(markdown: str, term: str, definition: str) -> str:
    """Insert the new entry in alphabetical order without rewriting other entries."""
    term_key = term.casefold()
    offset = len(markdown)
    for heading, position in term_headings(markdown):
        heading_key = heading.casefold()
        if heading_key == term_key:
            raise ValueError(f"{term!r} already exists in GLOSSARY.md")
        if heading_key > term_key and offset == len(markdown):
            offset = position

    newline = "\r\n" if "\r\n" in markdown else "\n"
    before, after = markdown[:offset], markdown[offset:]
    if before and not before.endswith("\n"):
        before += newline
    if before and not before.endswith("\n" + newline):
        before += newline

    body = newline.join(definition.splitlines())
    entry = newline.join([f"## {term}", "", body, ""])
    if after:
        entry += newline
    return before + entry + after


def add_term(path: Path, term: str, definition: str) -> None:
    """Serialize additions and replace the glossary only after writing the update."""
    path = path.resolve(strict=True)
    directory = open_fd(path.parent, O_RDONLY)
    try:
        # The directory keeps its identity when the glossary is replaced.
        flock(directory, LOCK_EX)
        original = path.read_bytes().decode("utf-8")
        updated = insert_term(original, term, definition)

        with TemporaryDirectory(dir=path.parent) as staging:
            replacement = Path(staging) / path.name
            replacement.write_bytes(updated.encode("utf-8"))
            replacement.chmod(S_IMODE(path.stat().st_mode))
            replacement.replace(path)
    finally:
        close(directory)


def main() -> None:
    """Read two arguments and add the entry to the glossary."""
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("term", help="term to add")
    parser.add_argument("definition", help="definition of the term")
    arguments = parser.parse_args()
    term = arguments.term.strip()
    definition = arguments.definition.strip()

    if len(term.splitlines()) != 1:
        parser.error("the term must be nonempty single-line text")
    if not definition:
        parser.error("the definition must contain text")

    try:
        if term_headings(definition):
            raise ValueError("put each glossary term in a separate entry")
        add_term(Path("GLOSSARY.md"), term, definition)
    except FileNotFoundError:
        parser.error("run this script from the directory containing GLOSSARY.md")
    except (OSError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
