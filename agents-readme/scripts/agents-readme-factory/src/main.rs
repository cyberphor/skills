use std::env;
use std::process::ExitCode;

use agents_readme_factory::{USAGE, create};

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    if matches!(arguments.as_slice(), [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match create(arguments) {
        Ok(path) => {
            println!("Created {}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("agents-readme-factory: {error}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
