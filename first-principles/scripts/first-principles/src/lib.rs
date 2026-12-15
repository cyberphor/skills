use serde_json::Value;

fn bullets(entries: &Value, field: &str) -> Result<Vec<String>, String> {
    let entries = entries
        .as_array()
        .ok_or_else(|| format!("{field} must be a list"))?;
    let mut lines = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let text = entry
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
            let number = index + 1;
            return Err(format!(
                "{field} entry {number} must be nonempty single-line text"
            ));
        }
        lines.push(format!("* {text}"));
    }
    Ok(lines)
}

/// Render the principles and open questions as separate sections.
pub fn render(input: &Value) -> Result<String, String> {
    if !input.is_object() {
        return Err(String::from(
            "expected a JSON object with a principles list",
        ));
    }

    let principles = bullets(&input["principles"], "principles")?;
    let mut markdown = String::from("# Principles\n");
    if !principles.is_empty() {
        markdown.push('\n');
        markdown.push_str(&principles.join("\n"));
        markdown.push('\n');
    }
    if let Some(entries) = input.get("open_questions") {
        let questions = bullets(entries, "open_questions")?;
        if !questions.is_empty() {
            markdown.push_str("\n## Open Questions\n\n");
            markdown.push_str(&questions.join("\n"));
            markdown.push('\n');
        }
    }
    Ok(markdown)
}
