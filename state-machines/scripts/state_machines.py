"""Read a JSON array of state machines from standard input and write Markdown."""

# Standard library imports.
from argparse import ArgumentParser
from json import load
from sys import stdin

MERMAID_ESCAPES = str.maketrans({char: f"#{ord(char)};" for char in '"#%;&<>`'})


def read_text(value: object, field: str) -> str:
    """Require nonempty text on a single line."""
    if not isinstance(value, str) or len(value.strip().splitlines()) != 1:
        raise ValueError(f"{field} must be nonempty single-line text")
    return value.strip()


def markdown_table(headers: tuple[str, ...], rows: list[tuple[str, ...]]) -> str:
    """Escape cell delimiters and align the columns."""
    cells = [headers]
    for row in rows:
        cells.append(
            tuple(cell.replace("\\", "\\\\").replace("|", "\\|") for cell in row)
        )

    widths = [max(map(len, column)) for column in zip(*cells)]
    cells.insert(1, tuple("-" * width for width in widths))
    return "\n".join(
        "| " + " | ".join(cell.ljust(width) for cell, width in zip(row, widths)) + " |"
        for row in cells
    )


def render_machine(machine: object, index: int) -> str:
    """Render an entity's diagram, state table, transitions, and invariants."""
    if not isinstance(machine, dict):
        raise TypeError(f"state machine {index} must be an object")

    name = read_text(machine.get("name"), f"state machine {index} name")
    states = machine.get("states")
    if not isinstance(states, dict) or not states:
        raise ValueError(
            f"{name} states must be a nonempty object of names and meanings"
        )

    state_rows = []
    state_ids = {}
    diagram = ["```mermaid", "stateDiagram-v2"]
    for number, (state, meaning) in enumerate(states.items(), start=1):
        state = read_text(state, f"{name} state name")
        if state in state_ids:
            raise ValueError(f"{name} has more than one state named {state!r}")

        state_id = f"S{number}"
        state_ids[state] = state_id
        state_rows.append(
            (state, read_text(meaning, f"{name} state {state!r} meaning"))
        )
        label = state.translate(MERMAID_ESCAPES)
        diagram.append(f'    state "{label}" as {state_id}')

    initial = read_text(machine.get("initial"), f"{name} initial state")
    if initial not in state_ids:
        raise ValueError(f"{name} initial state {initial!r} is missing from states")
    diagram.append(f"    [*] --> {state_ids[initial]}")

    transitions = machine.get("transitions")
    if not isinstance(transitions, list):
        raise TypeError(f"{name} transitions must be a list")

    transition_rows = []
    for number, transition in enumerate(transitions, start=1):
        field = f"{name} transition {number}"
        if not isinstance(transition, dict):
            raise TypeError(f"{field} must be an object")

        current = read_text(transition.get("current"), f"{field} current state")
        event = read_text(transition.get("event"), f"{field} event")
        preconditions = read_text(
            transition.get("preconditions"), f"{field} preconditions"
        )
        following = read_text(transition.get("next"), f"{field} next state")
        effects = read_text(transition.get("effects"), f"{field} effects")
        for state in (current, following):
            if state not in state_ids:
                raise ValueError(f"{field} refers to undefined state {state!r}")

        transition_rows.append((current, event, preconditions, following, effects))
        label = event.translate(MERMAID_ESCAPES)
        diagram.append(f"    {state_ids[current]} --> {state_ids[following]}: {label}")
    diagram.append("```")

    invariants = machine.get("invariants")
    if not isinstance(invariants, list):
        raise TypeError(f"{name} invariants must be a list")

    lines = [f"## {name}", ""]
    if "summary" in machine:
        lines.extend([read_text(machine["summary"], f"{name} summary"), ""])
    lines.extend(diagram)
    lines.extend(
        ["", "### States", "", markdown_table(("State", "Meaning"), state_rows)]
    )
    headers = ("Current State", "Event", "Preconditions", "Next State", "Effects")
    lines.extend(["", "### Transitions", "", markdown_table(headers, transition_rows)])
    lines.extend(["", "### Invariants", ""])
    lines.extend(f"* {read_text(entry, f'{name} invariant')}" for entry in invariants)
    return "\n".join(lines).rstrip()


def render(state_machines: object) -> str:
    """Render each state machine as a Markdown section."""
    if not isinstance(state_machines, list):
        raise TypeError("expected a JSON array of state machines")

    sections = ["# State Machines"]
    sections.extend(
        render_machine(machine, index)
        for index, machine in enumerate(state_machines, start=1)
    )
    return "\n\n".join(sections) + "\n"


def main() -> None:
    """Read and render the state machines."""
    parser = ArgumentParser(description=__doc__)
    parser.parse_args()

    try:
        markdown = render(load(stdin))
    except (TypeError, ValueError) as error:
        parser.error(str(error))
    print(markdown, end="")


if __name__ == "__main__":
    main()
