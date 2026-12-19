use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

pub fn create_challenge(arguments: &[String]) -> io::Result<()> {
    let [filename, task, conditions, standard] = arguments else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected: ctffactory FILE.md TASK CONDITIONS STANDARD",
        ));
    };
    let path: &Path = Path::new(filename);
    if path.extension().is_none_or(|extension| extension != "md") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a Markdown filename ending in .md",
        ));
    }

    let mut challenge: String = String::new();
    for (heading, content) in [
        ("Task", task),
        ("Conditions", conditions),
        ("Standard", standard),
    ] {
        let content: &str = content.trim();
        if content.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("expected nonempty text for {heading}"),
            ));
        }
        challenge.push_str(&format!("## {heading}\n\n{content}\n\n"));
    }

    let mut file: File = File::create_new(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("expected a new writable file at {filename}: {error}"),
        )
    })?;
    file.write_all(challenge.trim_end().as_bytes())?;
    file.write_all(b"\n")
}
