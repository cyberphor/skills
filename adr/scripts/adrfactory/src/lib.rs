use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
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
            "--consequences" => "consequences",
            "--output-dir" => "output-dir",
            _ => return Err(invalid_input(format!("Unknown option {flag}"))),
        };

        if value.trim().is_empty() {
            return Err(invalid_input(format!("Expected non-empty text for {flag}")));
        }
        if fields.insert(field, value.as_str()).is_some() {
            return Err(invalid_input(format!("Duplicate option {flag}")));
        }
    }

    for field in ["title", "context", "decision", "status", "consequences"] {
        if !fields.contains_key(field) {
            return Err(invalid_input(format!("Expected required option --{field}")));
        }
    }

    let title = fields["title"];
    if title.contains(['\n', '\r']) {
        return Err(invalid_input(
            "Expected --title to contain a single line of text",
        ));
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
        let number = if let Some(number) = stem.strip_prefix("adr-") {
            number
        } else if let Some((number, title)) = stem.split_once('-')
            && number.len() >= 4
            && !title.is_empty()
        {
            number
        } else {
            continue;
        };
        if number.is_empty() || !number.bytes().all(|digit| digit.is_ascii_digit()) {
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

fn render_adr(number: u64, fields: &BTreeMap<&str, &str>) -> String {
    format!(
        "# ADR {number}: {}\n\n## Context\n\n{}\n\n## Decision\n\n{}\n\n## Status\n\n{}\n\n## Consequences\n\n{}\n",
        fields["title"],
        fields["context"],
        fields["decision"],
        fields["status"],
        fields["consequences"],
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

fn create_adr(directory: &Path, fields: &BTreeMap<&str, &str>) -> io::Result<PathBuf> {
    fs::create_dir_all(directory)?;

    // Titles differ between writers, so lock numbering separately from the ADR file.
    let lock_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join(".adrfactory.lock"))?;
    lock_file.lock()?;

    let slug = title_slug(fields["title"]);
    loop {
        let number: u64 = next_adr_number(directory)?;
        let path: PathBuf = directory.join(format!("{number:04}-{slug}.md"));
        let file_result = OpenOptions::new().write(true).create_new(true).open(&path);

        match file_result {
            Ok(mut file) => {
                if let Err(error) = file.write_all(render_adr(number, fields).as_bytes()) {
                    drop(file);
                    let _ = fs::remove_file(&path);
                    return Err(error);
                }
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
            "Usage: adrfactory --title TITLE --context CONTEXT --decision DECISION --status STATUS --consequences CONSEQUENCES [--output-dir PATH]\n\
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
