use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

const DEFAULT_ADR_DIRECTORY: &str = ".adr";
const MAX_TITLE_SLUG_BYTES: usize = 255 - 20 - "-.md".len();

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn parse_arguments(args: &[String]) -> io::Result<BTreeMap<&str, &str>> {
    let mut fields = BTreeMap::new();
    let mut options = args.iter();

    while let Some(flag) = options.next() {
        let value = options
            .next()
            .ok_or_else(|| invalid_input(format!("Expected a value after {flag}")))?;
        let field = match flag.as_str() {
            "--title" => "title",
            "--context" => "context",
            "--decision" => "decision",
            "--status" => "status",
            "--easier" => "easier",
            "--harder" => "harder",
            "--risk" => "risk",
            "--superseded-by" => "superseded-by",
            "--output-dir" => "output-dir",
            "--output-file" => "output-file",
            _ => return Err(invalid_input(format!("Unknown option {flag}"))),
        };

        if value.trim().is_empty() {
            return Err(invalid_input(format!("Expected non-empty text for {flag}")));
        }
        if fields.insert(field, value.as_str()).is_some() {
            return Err(invalid_input(format!("Duplicate option {flag}")));
        }
    }

    if let Some(&file_name) = fields.get("output-file") {
        if Path::new(file_name).file_name() != Some(OsStr::new(file_name)) {
            return Err(invalid_input(
                "Expected --output-file to contain a filename without a directory path",
            ));
        }
    } else if !fields.contains_key("title") {
        return Err(invalid_input("Expected --title or --output-file"));
    }

    if let Some(title) = fields.get("title")
        && title.contains(['\n', '\r'])
    {
        return Err(invalid_input(
            "Expected --title to contain a single line of text",
        ));
    }

    for field in ["decision", "context", "easier", "harder", "risk", "status"] {
        if !fields.contains_key(field) {
            return Err(invalid_input(format!("Expected required option --{field}")));
        }
    }

    Ok(fields)
}

fn next_adr_number(directory: &Path) -> io::Result<u64> {
    let mut latest_number: u64 = 0;
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(1),
        Err(error) => return Err(error),
    };

    for entry in entries {
        let entry = entry?;
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };
        let Some(stem) = file_name.strip_suffix(".md") else {
            continue;
        };
        let Some((number, title)) = stem.split_once('-') else {
            continue;
        };
        if number.len() < 4
            || !number.bytes().all(|digit| digit.is_ascii_digit())
            || title.is_empty()
        {
            continue;
        }
        let number: u64 = number.parse().map_err(|_| {
            invalid_input(format!(
                "Expected the ADR number in {file_name} to fit in an unsigned 64-bit integer"
            ))
        })?;
        latest_number = latest_number.max(number);
    }

    latest_number.checked_add(1).ok_or_else(|| {
        invalid_input("Expected the ADR number to fit in an unsigned 64-bit integer")
    })
}

fn render_adr(fields: &BTreeMap<&str, &str>) -> String {
    let superseded_by = fields.get("superseded-by").copied().unwrap_or("n/a");

    format!(
        "## Decision

**What are we proposing and/or going to do?**

{decision}

## Context

**What is motivating this change?**

{context}

## Consequences

**What will become easier to do because of this change?**

{easier}

**What will become harder to do because of this change?**

{harder}

**How does this change increase or reduce the current level of risk (in the context of security, privacy, financial, and/or performance)?**

{risk}

## Status

**What is the status of this change (i.e., proposed, accepted, rejected, deprecated, or superseded)?**

{status}

**If the change has been superseded, what URL can we use to read and reference the new Architecture Decision Record?**

{superseded_by}
",
        decision = fields["decision"],
        context = fields["context"],
        easier = fields["easier"],
        harder = fields["harder"],
        risk = fields["risk"],
        status = fields["status"],
    )
}

fn title_slug(title: &str) -> String {
    let slug = title
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase();
    if slug.is_empty() {
        return String::from("decision");
    }

    let mut end = slug.len().min(MAX_TITLE_SLUG_BYTES);
    while !slug.is_char_boundary(end) {
        end -= 1;
    }
    slug[..end].trim_end_matches('-').to_owned()
}

#[cfg(not(unix))]
fn has_adr_number_conflict(directory: &Path, number: u64, path: &Path) -> io::Result<bool> {
    let prefix = format!("{number:04}-");
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.path() != path
            && let Some(name) = entry.file_name().to_str()
            && name.starts_with(&prefix)
            && name.ends_with(".md")
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn write_adr(mut file: File, path: &Path, contents: &str) -> io::Result<()> {
    if let Err(error) = file.write_all(contents.as_bytes()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}

fn create_adr(directory: &Path, fields: &BTreeMap<&str, &str>) -> io::Result<PathBuf> {
    fs::create_dir_all(directory)?;

    // Serialize number assignment on Unix without adding a lock file to the directory.
    #[cfg(unix)]
    let directory_handle = File::open(directory)?;
    #[cfg(unix)]
    directory_handle.lock()?;

    let contents = render_adr(fields);
    if let Some(&file_name) = fields.get("output-file") {
        let path = directory.join(file_name);
        let file = File::create_new(&path)?;
        write_adr(file, &path, &contents)?;
        return Ok(path);
    }

    let slug = title_slug(fields["title"]);
    loop {
        let number: u64 = next_adr_number(directory)?;
        let path: PathBuf = directory.join(format!("{number:04}-{slug}.md"));
        match File::create_new(&path) {
            Ok(file) => {
                // Where directory locking is unavailable, release the new file and retry
                // if another writer claimed the same number with a different title.
                #[cfg(not(unix))]
                match has_adr_number_conflict(directory, number, &path) {
                    Ok(false) => {}
                    conflict => {
                        drop(file);
                        fs::remove_file(&path)?;
                        conflict?;
                        continue;
                    }
                }
                write_adr(file, &path, &contents)?;
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

pub fn run(args: impl IntoIterator<Item = String>) -> io::Result<()> {
    let args: Vec<String> = args.into_iter().collect();
    if args == ["--help"] || args == ["-h"] {
        println!(
            "Usage: adrfactory --decision DECISION --context CONTEXT \\
                  --easier TEXT --harder TEXT --risk TEXT --status STATUS \\
                  [--title TITLE] [--output-file NAME] [--output-dir PATH] \\
                  [--superseded-by URL]

Use --title to generate a numbered filename, or --output-file to set the exact filename.
If both are supplied, --output-file takes precedence.

Omitted --superseded-by uses 'n/a'.

Run from the project root. The default output directory is {DEFAULT_ADR_DIRECTORY}/."
        );
        return Ok(());
    }

    let fields: BTreeMap<&str, &str> = parse_arguments(&args)?;
    let directory = fields
        .get("output-dir")
        .copied()
        .unwrap_or(DEFAULT_ADR_DIRECTORY);
    let path: PathBuf = create_adr(Path::new(directory), &fields)?;
    println!("{}", path.display());
    Ok(())
}
