use serde_json::Value;

fn read_text<'a>(value: &'a Value, field: &str) -> Result<&'a str, String> {
    let text = value
        .as_str()
        .unwrap_or_default()
        .trim_matches(|character: char| {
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

fn bullets(entries: &Value, field: &str) -> Result<Vec<String>, String> {
    let entries = entries
        .as_array()
        .ok_or_else(|| format!("{field} must be a list"))?;
    entries
        .iter()
        .map(|entry| read_text(entry, field).map(|text| format!("* {text}")))
        .collect()
}

/// Render the root, ownership, and invariants for each aggregate.
pub fn render(aggregates: &Value) -> Result<String, String> {
    let aggregates = aggregates
        .as_array()
        .ok_or_else(|| String::from("expected a JSON array of aggregates"))?;

    let mut markdown = String::from("# Aggregates\n");
    for (index, aggregate) in aggregates.iter().enumerate() {
        let number = index + 1;
        if !aggregate.is_object() {
            return Err(format!("aggregate {number} must be an object"));
        }

        let name = read_text(&aggregate["name"], &format!("aggregate {number} name"))?;
        let root = read_text(&aggregate["root"], &format!("{name} root"))?;
        let owned = bullets(&aggregate["owns"], &format!("{name} owns"))?;
        let invariants = bullets(&aggregate["invariants"], &format!("{name} invariants"))?;

        markdown.push_str(&format!("\n## {name}\n\n**Root** {root}\n"));
        if !owned.is_empty() {
            markdown.push_str("\n### Owned Objects\n\n");
            markdown.push_str(&owned.join("\n"));
            markdown.push('\n');
        }
        markdown.push_str("\n### Invariants\n\n");
        if !invariants.is_empty() {
            markdown.push_str(&invariants.join("\n"));
            markdown.push('\n');
        }
    }
    markdown.truncate(markdown.trim_end().len());
    markdown.push('\n');
    Ok(markdown)
}
