use std::cmp::Ordering;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

pub const USAGE: &str = "\
Usage: agents-readme-factory --purpose TEXT --desired-outcome TEXT --capability TEXT
       --metric TEXT --eval TEXT --unit count|percent --measurement NUMBER
       --comparison at-least|at-most|exactly --standard NUMBER
       [--output-dir DIRECTORY]

Repeat --capability as needed. Start each table row with --metric.
Use whole numbers for counts and decimal numbers from 0 to 100 for percentages.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Count,
    Percent,
}
#[derive(Clone, Copy)]
enum Comparison {
    AtLeast,
    AtMost,
    Exactly,
}
struct MetricRow {
    metric: String,
    eval: String,
    measurement: String,
    comparison: Comparison,
    standard: String,
    judgment: &'static str,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Percent {
    whole: u8,
    fraction: String,
}

struct Instructions {
    purpose: String,
    desired_outcome: String,
    capabilities: Vec<String>,
    rows: Vec<MetricRow>,
}
#[derive(Default)]
struct RowBuilder {
    metric: Option<String>,
    eval: Option<String>,
    unit: Option<Unit>,
    measurement: Option<String>,
    comparison: Option<Comparison>,
    standard: Option<String>,
}

impl RowBuilder {
    fn finish(self) -> Result<MetricRow, String> {
        let metric = self.metric.ok_or("expected --metric TEXT")?;
        let eval = self.eval.ok_or("expected --eval TEXT for metric")?;
        let unit = self
            .unit
            .ok_or("expected --unit count|percent for metric")?;
        let measurement = self
            .measurement
            .ok_or("expected --measurement NUMBER for metric")?;
        let comparison = self
            .comparison
            .ok_or("expected --comparison at-least|at-most|exactly for metric")?;
        let standard = self
            .standard
            .ok_or("expected --standard NUMBER for metric")?;
        let (measurement, standard, ordering) = match unit {
            Unit::Count => {
                let measurement = parse_count(&measurement, "--measurement")?;
                let standard = parse_count(&standard, "--standard")?;
                (
                    measurement.to_string(),
                    standard.to_string(),
                    measurement.cmp(&standard),
                )
            }
            Unit::Percent => {
                let measurement = Percent::parse(&measurement, "--measurement")?;
                let standard = Percent::parse(&standard, "--standard")?;
                (
                    measurement.render(),
                    standard.render(),
                    measurement.cmp(&standard),
                )
            }
        };
        Ok(MetricRow {
            metric,
            eval,
            measurement,
            comparison,
            standard,
            judgment: comparison.judgment(ordering),
        })
    }
}

fn parse_count(value: &str, flag: &str) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("expected a nonnegative whole number for {flag}"))
}

impl Percent {
    fn parse(value: &str, flag: &str) -> Result<Self, String> {
        let expected = || format!("expected a decimal percentage from 0 to 100 for {flag}");
        let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
        let whole: u8 = whole.parse().map_err(|_| expected())?;
        if !fraction.bytes().all(|digit| digit.is_ascii_digit()) {
            return Err(expected());
        }
        let fraction = fraction.trim_end_matches('0');
        if whole > 100 || (whole == 100 && !fraction.is_empty()) {
            return Err(expected());
        }
        // With trailing zeros removed, fractional digits sort in numeric order.
        Ok(Self {
            whole,
            fraction: fraction.into(),
        })
    }

    fn render(&self) -> String {
        if self.fraction.is_empty() {
            format!("{}%", self.whole)
        } else {
            format!("{}.{}%", self.whole, self.fraction)
        }
    }
}

fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<(Instructions, PathBuf), String> {
    let mut arguments = arguments.into_iter();
    let mut purpose = None;
    let mut desired_outcome = None;
    let mut output_dir = None;
    let mut capabilities = Vec::new();
    let mut rows = Vec::new();
    let mut row: Option<RowBuilder> = None;
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--purpose") if purpose.is_none() => {
                purpose = Some(take_text(&mut arguments, "--purpose TEXT")?)
            }
            Some("--desired-outcome") if desired_outcome.is_none() => {
                desired_outcome = Some(take_text(&mut arguments, "--desired-outcome TEXT")?)
            }
            Some("--capability") => {
                capabilities.push(take_text(&mut arguments, "--capability TEXT")?)
            }
            Some("--output-dir") if output_dir.is_none() => {
                output_dir = Some(PathBuf::from(
                    arguments.next().ok_or("expected --output-dir DIRECTORY")?,
                ))
            }
            Some("--metric") => {
                if let Some(previous) = row.take() {
                    rows.push(previous.finish()?);
                }
                row = Some(RowBuilder {
                    metric: Some(take_text(&mut arguments, "--metric TEXT")?),
                    ..RowBuilder::default()
                });
            }
            Some("--eval") => set(
                &mut row,
                "eval",
                take_text(&mut arguments, "--eval TEXT")?,
                |row| &mut row.eval,
            )?,
            Some("--unit") => {
                let value = take_text(&mut arguments, "--unit count|percent")?;
                let unit = match value.as_str() {
                    "count" => Unit::Count,
                    "percent" => Unit::Percent,
                    _ => return Err("expected --unit to be count or percent".into()),
                };
                set(&mut row, "unit", unit, |row| &mut row.unit)?;
            }
            Some("--measurement") => set(
                &mut row,
                "measurement",
                take_text(&mut arguments, "--measurement NUMBER")?,
                |row| &mut row.measurement,
            )?,
            Some("--comparison") => {
                let value = take_text(&mut arguments, "--comparison at-least|at-most|exactly")?;
                let comparison = match value.as_str() {
                    "at-least" => Comparison::AtLeast,
                    "at-most" => Comparison::AtMost,
                    "exactly" => Comparison::Exactly,
                    _ => {
                        return Err(
                            "expected --comparison to be at-least, at-most, or exactly".into()
                        );
                    }
                };
                set(&mut row, "comparison", comparison, |row| {
                    &mut row.comparison
                })?;
            }
            Some("--standard") => set(
                &mut row,
                "standard",
                take_text(&mut arguments, "--standard NUMBER")?,
                |row| &mut row.standard,
            )?,
            Some("--purpose" | "--desired-outcome" | "--output-dir") => {
                return Err(format!(
                    "expected {} at most once",
                    argument.to_string_lossy()
                ));
            }
            _ => {
                return Err(format!(
                    "unexpected argument: {}",
                    argument.to_string_lossy()
                ));
            }
        }
    }
    if let Some(last) = row {
        rows.push(last.finish()?);
    }
    let instructions = Instructions {
        purpose: purpose.ok_or("expected --purpose TEXT")?,
        desired_outcome: desired_outcome.ok_or("expected --desired-outcome TEXT")?,
        capabilities,
        rows,
    };
    instructions.validate()?;
    Ok((
        instructions,
        output_dir.unwrap_or_else(|| PathBuf::from(".")),
    ))
}

fn set<T>(
    row: &mut Option<RowBuilder>,
    name: &str,
    value: T,
    field: impl FnOnce(&mut RowBuilder) -> &mut Option<T>,
) -> Result<(), String> {
    let row = row
        .as_mut()
        .ok_or_else(|| format!("expected --metric before --{name}"))?;
    let slot = field(row);
    if slot.is_some() {
        return Err(format!("expected --{name} only once per metric"));
    }
    *slot = Some(value);
    Ok(())
}

fn take_text(
    arguments: &mut impl Iterator<Item = OsString>,
    expected: &str,
) -> Result<String, String> {
    arguments
        .next()
        .ok_or_else(|| format!("expected {expected}"))?
        .into_string()
        .map_err(|_| format!("expected UTF-8 text for {expected}"))
}

impl Instructions {
    fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("purpose", &self.purpose),
            ("desired outcome", &self.desired_outcome),
        ] {
            if value.trim().is_empty() || value.contains(['\n', '\r']) {
                return Err(format!("expected {name} to be nonblank single-line text"));
            }
        }
        if self.capabilities.is_empty()
            || self
                .capabilities
                .iter()
                .any(|value| value.trim().is_empty() || value.contains(['\n', '\r']))
        {
            return Err(
                "expected at least one --capability with nonblank, single-line text".into(),
            );
        }
        if self.rows.is_empty() {
            return Err("expected at least one --metric group".into());
        }
        for row in &self.rows {
            if row.metric.trim().is_empty()
                || row.eval.trim().is_empty()
                || row.metric.contains(['\n', '\r'])
                || row.eval.contains(['\n', '\r'])
            {
                return Err("expected each metric and eval to be nonblank single-line text".into());
            }
        }
        Ok(())
    }
}

pub fn create(arguments: impl IntoIterator<Item = OsString>) -> Result<PathBuf, String> {
    let (instructions, output_dir) = parse(arguments)?;
    if !output_dir.is_dir() {
        return Err(format!(
            "expected output directory {} to exist",
            output_dir.display()
        ));
    }
    let path = output_dir.join("AGENTS.md");
    let markdown = render(&instructions);
    let mut file = File::create_new(&path).map_err(|error| match error.kind() {
        io::ErrorKind::AlreadyExists => format!("{} already exists", path.display()),
        _ => format!("could not create {}: {error}", path.display()),
    })?;
    if let Err(error) = file.write_all(markdown.as_bytes()) {
        drop(file);
        let message = format!("could not write {}: {error}", path.display());
        if let Err(cleanup_error) = fs::remove_file(&path) {
            return Err(format!(
                "{message}. Could not remove partial file: {cleanup_error}"
            ));
        }
        return Err(message);
    }
    Ok(path)
}

fn render(instructions: &Instructions) -> String {
    let mut output = format!(
        "# AGENTS.md\n\n## Purpose\n\n{}\n\n## Desired Outcome\n\n{}\n\n## Capabilities\n\n",
        instructions.purpose.trim(),
        instructions.desired_outcome.trim()
    );
    append_list(&mut output, &instructions.capabilities);
    output.push_str("\n## Standards of Success\n\n| Metric | Eval | Measurement | Judgment |\n| --- | --- | --- | --- |\n");
    for row in &instructions.rows {
        let suffix = format!(" (standard: {} {})", row.comparison.text(), row.standard,);
        let eval = format!("{}{}", row.eval.trim(), suffix);
        output.push_str(&format!(
            "| {} | {} | {} | `{}` |\n",
            escape_table_cell(&row.metric),
            escape_table_cell(&eval),
            row.measurement,
            row.judgment,
        ));
    }
    output
}

impl Comparison {
    fn text(self) -> &'static str {
        match self {
            Comparison::AtLeast => "at least",
            Comparison::AtMost => "at most",
            Comparison::Exactly => "exactly",
        }
    }

    fn judgment(self, ordering: Ordering) -> &'static str {
        let passed = match self {
            Self::AtLeast => !ordering.is_lt(),
            Self::AtMost => !ordering.is_gt(),
            Self::Exactly => ordering.is_eq(),
        };
        if passed { "PASS" } else { "FAIL" }
    }
}
fn escape_table_cell(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    let mut preceding_backslashes = 0;
    for character in value.trim().chars() {
        if character == '|' && preceding_backslashes % 2 == 0 {
            escaped.push('\\');
        }
        escaped.push(character);
        if character == '\\' {
            preceding_backslashes += 1;
        } else {
            preceding_backslashes = 0;
        }
    }
    escaped
}
fn append_list(output: &mut String, values: &[String]) {
    for value in values {
        output.push_str(&format!("* {}\n", value.trim()));
    }
}
