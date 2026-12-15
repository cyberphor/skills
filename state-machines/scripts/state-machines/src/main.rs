use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use serde_json::Value;

use state_machines::render;

const COMMAND: &str = env!("CARGO_PKG_NAME");
const DESCRIPTION: &str =
    "Read a JSON array of state machines from standard input and write Markdown.";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("usage: {COMMAND} [-h]\n{COMMAND}: error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let has_help = arguments
        .iter()
        .take_while(|argument| argument.as_str() != "--")
        .any(|argument| {
            matches!(
                argument.as_str(),
                "-h" | "--h" | "--he" | "--hel" | "--help"
            )
        });

    if has_help {
        println!(
            "usage: {COMMAND} [-h]\n\n{DESCRIPTION}\n\noptions:\n  -h, --help  show this help message and exit"
        );
        return Ok(());
    }
    if !arguments.is_empty() {
        return Err(format!("unrecognized arguments: {}", arguments.join(" ")));
    }

    let input: Value = serde_json::from_reader(io::stdin().lock())
        .map_err(|error| format!("expected JSON on standard input: {error}"))?;
    let markdown = render(&input)?;
    io::stdout()
        .lock()
        .write_all(markdown.as_bytes())
        .map_err(|error| format!("could not write Markdown: {error}"))
}
