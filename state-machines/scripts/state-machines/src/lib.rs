use std::collections::HashMap;
use std::fmt::Write;

use serde_json::Value;

fn read_text<'a>(value: Option<&'a str>, field: &str) -> Result<&'a str, String> {
    let text = value.unwrap_or_default().trim_matches(|character: char| {
        character.is_whitespace() || matches!(character, '\u{1c}'..='\u{1f}')
    });
    if text.is_empty()
        || text.contains([
            '\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}',
            '\u{2029}',
        ])
    {
        return Err(format!("{field} must be nonempty single-line text"));
    }
    Ok(text)
}

fn quote_state_name(name: &str) -> String {
    let quote = if name.contains('\'') && !name.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut quoted = String::new();
    quoted.push(quote);
    for character in name.chars() {
        match character {
            '\t' => quoted.push_str("\\t"),
            '\\' => quoted.push_str("\\\\"),
            character if character == quote => {
                quoted.push('\\');
                quoted.push(character);
            }
            character if character.is_control() => {
                write!(quoted, "\\x{:02x}", u32::from(character)).expect("write to String");
            }
            character => quoted.push(character),
        }
    }
    quoted.push(quote);
    quoted
}

fn escape_mermaid(label: &str) -> String {
    let mut escaped = String::new();
    for character in label.chars() {
        if matches!(character, '"' | '#' | '%' | ';' | '&' | '<' | '>' | '`') {
            write!(escaped, "#{};", u32::from(character)).expect("write to String");
        } else {
            escaped.push(character);
        }
    }
    escaped
}

fn markdown_table<const COLUMN_COUNT: usize>(
    headers: [&str; COLUMN_COUNT],
    rows: &[[&str; COLUMN_COUNT]],
) -> String {
    let mut cells = vec![headers.map(str::to_owned)];
    cells.extend(
        rows.iter()
            .map(|row| row.map(|cell| cell.replace('\\', "\\\\").replace('|', "\\|"))),
    );

    let widths: [usize; COLUMN_COUNT] = std::array::from_fn(|column| {
        cells
            .iter()
            .map(|row| row[column].chars().count())
            .max()
            .unwrap_or_default()
    });
    cells.insert(1, widths.map(|width| "-".repeat(width)));

    let lines: Vec<String> = cells
        .iter()
        .map(|row| {
            let mut line = String::from("|");
            for (cell, width) in row.iter().zip(widths) {
                write!(line, " {cell:<width$} |").expect("write to String");
            }
            line
        })
        .collect();
    lines.join("\n")
}

fn render_machine(machine: &Value, number: usize) -> Result<String, String> {
    if !machine.is_object() {
        return Err(format!("state machine {number} must be an object"));
    }

    let name = read_text(
        machine["name"].as_str(),
        &format!("state machine {number} name"),
    )?;
    let states = machine["states"]
        .as_object()
        .filter(|states| !states.is_empty())
        .ok_or_else(|| format!("{name} states must be a nonempty object of names and meanings"))?;

    let mut state_rows = Vec::new();
    let mut state_ids = HashMap::new();
    let mut diagram = String::from("```mermaid\nstateDiagram-v2\n");
    for (index, (state, meaning)) in states.iter().enumerate() {
        let state = read_text(Some(state), &format!("{name} state name"))?;
        let state_id = index + 1;
        if state_ids.insert(state, state_id).is_some() {
            return Err(format!(
                "{name} has more than one state named {}",
                quote_state_name(state)
            ));
        }

        let meaning = read_text(
            meaning.as_str(),
            &format!("{name} state {} meaning", quote_state_name(state)),
        )?;
        state_rows.push([state, meaning]);
        let label = escape_mermaid(state);
        writeln!(diagram, "    state \"{label}\" as S{state_id}").expect("write to String");
    }

    let initial = read_text(
        machine["initial"].as_str(),
        &format!("{name} initial state"),
    )?;
    let initial_id = state_ids.get(initial).ok_or_else(|| {
        format!(
            "{name} initial state {} is missing from states",
            quote_state_name(initial)
        )
    })?;
    writeln!(diagram, "    [*] --> S{initial_id}").expect("write to String");

    let transitions = machine["transitions"]
        .as_array()
        .ok_or_else(|| format!("{name} transitions must be a list"))?;
    let mut transition_rows = Vec::new();
    for (index, transition) in transitions.iter().enumerate() {
        let field = format!("{name} transition {}", index + 1);
        if !transition.is_object() {
            return Err(format!("{field} must be an object"));
        }

        let current = read_text(
            transition["current"].as_str(),
            &format!("{field} current state"),
        )?;
        let event = read_text(transition["event"].as_str(), &format!("{field} event"))?;
        let preconditions = read_text(
            transition["preconditions"].as_str(),
            &format!("{field} preconditions"),
        )?;
        let following = read_text(transition["next"].as_str(), &format!("{field} next state"))?;
        let effects = read_text(transition["effects"].as_str(), &format!("{field} effects"))?;

        let get_id = |state| {
            state_ids.get(state).ok_or_else(|| {
                format!(
                    "{field} refers to undefined state {}",
                    quote_state_name(state)
                )
            })
        };
        let current_id = get_id(current)?;
        let following_id = get_id(following)?;
        transition_rows.push([current, event, preconditions, following, effects]);
        let label = escape_mermaid(event);
        writeln!(diagram, "    S{current_id} --> S{following_id}: {label}")
            .expect("write to String");
    }
    diagram.push_str("```");

    let invariants = machine["invariants"]
        .as_array()
        .ok_or_else(|| format!("{name} invariants must be a list"))?;

    let mut markdown = format!("## {name}\n\n");
    if let Some(summary) = machine.get("summary") {
        let summary = read_text(summary.as_str(), &format!("{name} summary"))?;
        write!(markdown, "{summary}\n\n").expect("write to String");
    }
    let states_table = markdown_table(["State", "Meaning"], &state_rows);
    let transitions_table = markdown_table(
        [
            "Current State",
            "Event",
            "Preconditions",
            "Next State",
            "Effects",
        ],
        &transition_rows,
    );
    write!(
        markdown,
        "{diagram}\n\n### States\n\n{states_table}\n\n### Transitions\n\n{transitions_table}\n\n### Invariants"
    )
    .expect("write to String");

    if !invariants.is_empty() {
        markdown.push('\n');
        for invariant in invariants {
            let invariant = read_text(invariant.as_str(), &format!("{name} invariant"))?;
            write!(markdown, "\n* {invariant}").expect("write to String");
        }
    }
    Ok(markdown)
}

/// Render each state machine as a Markdown section.
pub fn render(state_machines: &Value) -> Result<String, String> {
    let state_machines = state_machines
        .as_array()
        .ok_or_else(|| String::from("expected a JSON array of state machines"))?;
    let mut sections = vec![String::from("# State Machines")];
    for (index, machine) in state_machines.iter().enumerate() {
        sections.push(render_machine(machine, index + 1)?);
    }
    Ok(sections.join("\n\n") + "\n")
}
