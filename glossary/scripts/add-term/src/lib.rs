use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::LazyLock;

use clap::{CommandFactory, Parser, error::ErrorKind};
use regex::Regex;
use tempfile::NamedTempFile;

const GLOSSARY: &str = "GLOSSARY.md";

static LINE_BREAK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\r\n|[\n\r\x0B\x0C\x1C-\x1E\x{85}\x{2028}\x{2029}]").unwrap());
static FENCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ {0,3}(`{3,}|~{3,})(.*)$").unwrap());
static TERM_HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}##[ \t]+(.+?)(?:[ \t]+#+)?[ \t]*$").unwrap());

#[derive(Parser)]
#[command(about = "Insert a term into the GLOSSARY.md in the current directory.")]
struct Arguments {
    /// Term to add.
    term: String,
    /// Definition of the term.
    definition: String,
}

pub fn run() {
    let arguments = Arguments::parse();
    let term = arguments.term.trim();
    let definition = arguments.definition.trim();
    if let Err(error) = add_term(Path::new(GLOSSARY), term, definition) {
        let message = if error.kind() == io::ErrorKind::NotFound {
            "run this command from the directory containing GLOSSARY.md".to_owned()
        } else {
            error.to_string()
        };
        Arguments::command()
            .error(ErrorKind::InvalidValue, message)
            .exit();
    }
}

pub fn add_term(path: &Path, term: &str, definition: &str) -> io::Result<()> {
    if term.is_empty() || LINE_BREAK.is_match(term) {
        return Err(invalid("the term must be nonempty single-line text"));
    }
    if definition.is_empty() {
        return Err(invalid("the definition must contain text"));
    }
    if !term_headings(definition)?.is_empty() {
        return Err(invalid("put each glossary term in a separate entry"));
    }

    let path = path.canonicalize()?;
    let parent = path
        .parent()
        .ok_or_else(|| invalid("expected a path to a glossary file"))?;
    let directory = File::open(parent)?;
    // Lock the directory so replacing the file does not replace the locked inode.
    directory.lock()?;
    let original = fs::read_to_string(&path)?;
    let updated = insert_term(&original, term, definition)?;

    let mut replacement = NamedTempFile::new_in(parent)?;
    replacement.write_all(updated.as_bytes())?;
    replacement
        .as_file()
        .set_permissions(fs::metadata(&path)?.permissions())?;
    replacement.persist(path)?;
    Ok(())
}

fn insert_term(markdown: &str, term: &str, definition: &str) -> io::Result<String> {
    let term_key = caseless::default_case_fold_str(term);
    let mut insertion_offset = markdown.len();
    for (heading, offset) in term_headings(markdown)? {
        let heading_key = caseless::default_case_fold_str(heading);
        if heading_key == term_key {
            return Err(invalid(format!("{term:?} already exists in GLOSSARY.md")));
        }
        if heading_key > term_key && insertion_offset == markdown.len() {
            insertion_offset = offset;
        }
    }

    let newline = if markdown.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let (before, after) = markdown.split_at(insertion_offset);
    let mut updated = before.to_owned();
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push_str(newline);
    }
    if !updated.is_empty() && !updated.ends_with(&format!("\n{newline}")) {
        updated.push_str(newline);
    }

    let body = LINE_BREAK.replace_all(definition, newline);
    updated.push_str(&format!("## {term}{newline}{newline}{body}{newline}"));
    if !after.is_empty() {
        updated.push_str(newline);
        updated.push_str(after);
    }
    Ok(updated)
}

fn term_headings(markdown: &str) -> io::Result<Vec<(&str, usize)>> {
    let mut headings = Vec::new();
    let mut opening_fence = "";
    let mut start = 0;
    let line_ends = LINE_BREAK
        .find_iter(markdown)
        .map(|line_break| line_break.end());
    for end in line_ends.chain(std::iter::once(markdown.len())) {
        let line = markdown[start..end].trim_end_matches(['\r', '\n']);
        if let Some(fence) = FENCE.captures(line) {
            let (_, [marker, suffix]) = fence.extract();
            if opening_fence.is_empty() {
                opening_fence = marker;
            } else if marker.starts_with(opening_fence) && suffix.trim().is_empty() {
                opening_fence = "";
            }
        } else if opening_fence.is_empty()
            && let Some(heading) = TERM_HEADING.captures(line)
        {
            let (_, [term]) = heading.extract();
            headings.push((term.trim(), start));
        }
        start = end;
    }

    if !opening_fence.is_empty() {
        return Err(invalid(
            "close the glossary's fenced code block before adding a term",
        ));
    }
    Ok(headings)
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}
