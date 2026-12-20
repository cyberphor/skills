use std::{env, error::Error, fs, path::{Path, PathBuf}, process};

fn main() {
    if let Err(error) = run() {
        eprintln!("watson: {error}");
        process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let command = args.next().ok_or("expected triage, document, or decide")?;
    let rest: Vec<String> = args.collect();
    match command.as_str() {
        "triage" => triage(&rest),
        "document" => document(&rest),
        "decide" => decide(&rest),
        "help" | "--help" | "-h" => { help(); Ok(()) },
        _ => Err(format!("unknown command '{command}'\n").into()),
    }
}

fn help() {
    println!("watson triage --tool TOOL --rule RULE --location LOCATION --verdict true-positive|false-positive\nwatson document FILE --scope TEXT --evidence TEXT\nwatson decide FILE --response accept|transfer|reduce|eliminate --action TEXT");
}

fn options(args: &[String], positional: bool) -> Result<(Option<String>, Vec<(String, String)>), Box<dyn Error>> {
    let mut pos = None;
    let mut opts = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let item = &args[i];
        if positional && !item.starts_with('-') && pos.is_none() {
            pos = Some(item.clone()); i += 1; continue;
        }
        if !item.starts_with("--") { return Err(format!("unexpected argument '{item}'").into()); }
        let key = item.trim_start_matches("--").to_owned();
        let value = args.get(i + 1).ok_or_else(|| format!("missing value for {item}"))?.clone();
        if value.starts_with("--") { return Err(format!("missing value for {item}").into()); }
        if opts.iter().any(|(k, _)| k == &key) { return Err(format!("option --{key} was supplied more than once").into()); }
        opts.push((key, value)); i += 2;
    }
    Ok((pos, opts))
}

fn required(opts: &[(String, String)], name: &str) -> Result<String, Box<dyn Error>> {
    opts.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).ok_or_else(|| format!("missing required --{name}").into())
}

fn safe_name(value: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in value.chars() {
        if c.is_ascii_alphanumeric() { out.push(c.to_ascii_lowercase()); dash = false; }
        else if !dash && !out.is_empty() { out.push('-'); dash = true; }
    }
    out.trim_matches('-').to_owned()
}

fn identity_path(dir: &str, tool: &str, rule: &str, location: &str) -> PathBuf {
    let base = [safe_name(tool), safe_name(rule), safe_name(location)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
    let identity = format!("{tool}\0{rule}\0{location}");
    let hash = identity.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    Path::new(dir).join(format!("{}-{hash:016x}.md", if base.is_empty() { "finding" } else { &base }))
}

fn triage(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (_, opts) = options(args, false)?;
    let tool = required(&opts, "tool")?;
    let rule = required(&opts, "rule")?;
    let location = required(&opts, "location")?;
    let verdict = required(&opts, "verdict")?;
    let dir = match verdict.as_str() { "true-positive" => "investigate", "false-positive" => "tune", _ => return Err("--verdict must be true-positive or false-positive".into()) };
    let path = identity_path(dir, &tool, &rule, &location);
    if path.exists() {
        println!("Finding already exists: {}", path.display());
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let body = format!("# Security finding\n\n- Tool: {tool}\n- Rule: {rule}\n- Location: {location}\n- Verdict: {verdict}\n\n## Scope\n\n_Not documented._\n\n## Evidence\n\n_Not documented._\n\n## Response\n\n_Not decided._\n");
    match fs::write(&path, body) {
        Ok(()) => println!("Created {}", path.display()),
        Err(_e) if path.exists() => println!("Finding already exists: {}", path.display()),
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

fn document(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (file, opts) = options(args, true)?;
    let path = PathBuf::from(file.ok_or("expected finding file path")?);
    let scope = required(&opts, "scope")?;
    let evidence = required(&opts, "evidence")?;
    let content = fs::read_to_string(&path)?;
    let content = replace_section(&content, "Scope", &scope)?;
    let content = replace_section(&content, "Evidence", &evidence)?;
    fs::write(&path, content)?;
    println!("Documented {}", path.display());
    Ok(())
}

fn decide(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (file, opts) = options(args, true)?;
    let path = PathBuf::from(file.ok_or("expected finding file path")?);
    let response = required(&opts, "response")?;
    if !["accept", "transfer", "reduce", "eliminate"].contains(&response.as_str()) { return Err("--response must be accept, transfer, reduce, or eliminate".into()); }
    let action = required(&opts, "action")?;
    let content = fs::read_to_string(&path)?;
    let evidence = section(&content, "Evidence")?;
    if evidence.trim().is_empty() || evidence.trim() == "_Not documented._" { return Err("cannot record a response until the finding has evidence; run watson document first".into()); }
    let content = replace_section(&content, "Response", &format!("Response: {response}\n\nNext action: {action}"))?;
    fs::write(&path, content)?;
    println!("Recorded {response} response in {}", path.display());
    Ok(())
}

fn section<'a>(text: &'a str, heading: &str) -> Result<&'a str, Box<dyn Error>> {
    let marker = format!("## {heading}\n");
    let start = text.find(&marker).ok_or_else(|| format!("finding file has no {heading} section"))? + marker.len();
    let tail = &text[start..];
    let end = tail.find("\n## ").unwrap_or(tail.len());
    Ok(tail[..end].trim())
}

fn replace_section(text: &str, heading: &str, value: &str) -> Result<String, Box<dyn Error>> {
    let marker = format!("## {heading}\n");
    let start = text.find(&marker).ok_or_else(|| format!("finding file has no {heading} section"))? + marker.len();
    let tail = &text[start..];
    let end = tail.find("\n## ").unwrap_or(tail.len());
    Ok(format!("{}{}\n{}", &text[..start], value, &tail[end..]))
}
