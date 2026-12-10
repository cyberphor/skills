use std::{
    collections::BTreeMap,
    env,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
};

const USAGE: &str =
    "Usage: agentfactory --name NAME --description DESCRIPTION --skill NAME [options]
  --name NAME
  --description DESCRIPTION
  --skill NAME      Repeatable. Use a skill installed under ~/.agents/skills/.
  --model MODEL
  --model-reasoning-effort EFFORT
  --set KEY=VALUE   Repeatable. Use a dotted key and a TOML value.
Run from the project root. Existing agent files are preserved.";

fn is_bare_key(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn toml_string(value: &str) -> String {
    let mut quoted = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\u{0000}'..='\u{001f}' | '\u{007f}' => {
                quoted.push_str(&format!("\\u{:04X}", ch as u32));
            }
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

pub fn run(args: impl IntoIterator<Item = String>) -> io::Result<()> {
    let args: Vec<_> = args.into_iter().collect();
    if args == ["--help"] || args == ["-h"] {
        println!("{USAGE}");
        return Ok(());
    }

    let mut required = BTreeMap::new();
    let mut skills = Vec::new();
    let mut settings = BTreeMap::new();
    let mut options = args.iter();
    while let Some(flag) = options.next() {
        let value = options
            .next()
            .ok_or_else(|| invalid_input(format!("Missing value for {flag}")))?;
        let (key, value) = match flag.as_str() {
            "--name" | "--description" => {
                if required.insert(flag.as_str(), value.as_str()).is_some() {
                    return Err(invalid_input(format!("Duplicate option {flag}")));
                }
                continue;
            }
            "--skill" => {
                let skill = value.as_str();
                if !is_bare_key(skill) {
                    return Err(invalid_input(format!(
                        "Expected a skill name using only ASCII letters, digits, hyphens, or underscores, got {skill:?}"
                    )));
                }
                if skills.contains(&skill) {
                    return Err(invalid_input(format!("Duplicate skill {skill:?}")));
                }
                skills.push(skill);
                continue;
            }
            "--model" => ("model", toml_string(value)),
            "--model-reasoning-effort" => ("model_reasoning_effort", toml_string(value)),
            "--set" => {
                let (key, value) = value
                    .split_once('=')
                    .ok_or_else(|| invalid_input("--set expects KEY=VALUE"))?;
                (key, value.trim().to_owned())
            }
            _ => return Err(invalid_input(format!("Unknown option {flag}"))),
        };

        let root_key = key.split('.').next().unwrap_or_default();
        if !key.split('.').all(is_bare_key) || value.is_empty() {
            return Err(invalid_input(format!("Invalid setting {key:?}")));
        }
        match root_key {
            "name" | "description" => {
                return Err(invalid_input(format!("{root_key} is a required field")));
            }
            "developer_instructions" => {
                return Err(invalid_input(
                    "Use --skill NAME to set developer_instructions",
                ));
            }
            _ => {}
        }
        if settings.insert(key, value).is_some() {
            return Err(invalid_input(format!("Duplicate setting {key}")));
        }
    }

    let required_value = |flag: &str| {
        required
            .get(flag)
            .copied()
            .ok_or_else(|| invalid_input(format!("Missing required option {flag}")))
    };
    let name = required_value("--name")?;
    let description = required_value("--description")?;
    if !is_bare_key(name) {
        return Err(invalid_input(
            "Agent names must use ASCII letters, digits, hyphens, or underscores",
        ));
    }
    if skills.is_empty() {
        return Err(invalid_input("Expected at least one --skill NAME"));
    }

    let skills_directory = env::home_dir()
        .ok_or_else(|| invalid_input("Expected a home directory containing .agents/skills"))?
        .join(".agents/skills");

    let mut config = format!(
        "name = {}\ndescription = {}\n",
        toml_string(name),
        toml_string(description)
    );
    if let Some(model) = settings.remove("model") {
        config.push_str(&format!("model = {model}\n"));
    }
    config.push_str(
        "developer_instructions = \"\"\"\n\
         Use the following skills under `~/.agents/skills/`.\n",
    );
    skills.sort_unstable();
    for skill in skills {
        let path = skills_directory.join(skill).join("SKILL.md");
        if !path.is_file() {
            return Err(invalid_input(format!(
                "Expected a skill file for {skill:?} at {}",
                path.display()
            )));
        }
        config.push_str("* ");
        config.push_str(skill);
        config.push('\n');
    }
    config.push_str("\"\"\"\n");
    for (key, value) in settings {
        config.push_str(&format!("{key} = {value}\n"));
    }

    let directory = Path::new(".codex/agents");
    fs::create_dir_all(directory)?;
    let path = directory.join(format!("{name}.toml"));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(config.as_bytes())?;
    println!("Created {}", path.display());
    Ok(())
}
