use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

use clap::{CommandFactory, Parser, ValueEnum};
use prakrit_noun::{decline, translit::hk_to_deva, Case, Gender};
use serde::Serialize;

/// Decline Prakrit nouns.
///
/// Stems may be written in Devanagari or Harvard-Kyoto. With no stems on the
/// command line, they are read from standard input, one per line.
#[derive(Parser)]
#[command(name = "prakrit-noun", version)]
struct Cli {
    /// Noun stems, e.g. deva or देव
    stems: Vec<String>,

    /// Gender of the stems
    #[arg(short, long, value_enum, ignore_case = true, default_value = "m")]
    gender: GenderArg,

    /// Script of the forms in the table output
    #[arg(short, long, value_enum, default_value = "both")]
    script: Script,

    /// Print a JSON array with one object per stem
    #[arg(long, conflicts_with = "script")]
    json: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum GenderArg {
    #[value(name = "m", alias = "masculine")]
    M,
    #[value(name = "f", alias = "feminine")]
    F,
    #[value(name = "n", alias = "neuter")]
    N,
}

#[derive(Clone, Copy, ValueEnum)]
enum Script {
    Both,
    Deva,
    Hk,
}

#[derive(Serialize)]
struct Forms {
    sg: Vec<String>,
    pl: Vec<String>,
}

#[derive(Serialize)]
struct JsonCase {
    case: &'static str,
    hk: Forms,
    devanagari: Forms,
}

#[derive(Serialize)]
struct Entry<'a> {
    input: &'a str,
    gender: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    cases: Option<Vec<JsonCase>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn deva(forms: &[String]) -> Vec<String> {
    forms.iter().map(|f| hk_to_deva(f)).collect()
}

fn json_case(c: Case) -> JsonCase {
    JsonCase {
        case: c.name,
        devanagari: Forms {
            sg: deva(&c.singular),
            pl: deva(&c.plural),
        },
        hk: Forms {
            sg: c.singular,
            pl: c.plural,
        },
    }
}

fn cell(forms: &[String], script: Script) -> String {
    if forms.is_empty() {
        return "-".to_string();
    }
    let shown: Vec<String> = forms
        .iter()
        .map(|f| match script {
            Script::Hk => f.clone(),
            Script::Deva => hk_to_deva(f),
            Script::Both => format!("{} ({f})", hk_to_deva(f)),
        })
        .collect();
    shown.join(", ")
}

/// Declines one stem and writes it out. Returns false if it was rejected.
fn emit(out: &mut impl Write, cli: &Cli, stem: &str, index: usize) -> io::Result<bool> {
    let gender = match cli.gender {
        GenderArg::M => Gender::Masculine,
        GenderArg::F => Gender::Feminine,
        GenderArg::N => Gender::Neuter,
    };
    let result = decline(stem, gender);
    let ok = result.is_ok();

    if cli.json {
        let (cases, error) = match result {
            Ok(cases) => (Some(cases.into_iter().map(json_case).collect()), None),
            Err(e) => (None, Some(e.to_string())),
        };
        let entry = Entry {
            input: stem,
            gender: gender.name(),
            cases,
            error,
        };
        out.write_all(if index == 0 { b"[\n" } else { b",\n" })?;
        serde_json::to_writer(out, &entry)?;
        return Ok(ok);
    }

    match result {
        Ok(cases) => {
            if index > 0 {
                writeln!(out)?;
            }
            writeln!(out, "{} ({})", stem.trim(), gender.name())?;
            for c in cases {
                writeln!(out, "{}", c.name)?;
                writeln!(out, "  sg: {}", cell(&c.singular, cli.script))?;
                writeln!(out, "  pl: {}", cell(&c.plural, cli.script))?;
            }
        }
        Err(e) => {
            out.flush()?;
            eprintln!("prakrit-noun: {}: {e}", stem.trim());
        }
    }
    Ok(ok)
}

/// Returns true if every stem was declined.
fn run(cli: &Cli) -> io::Result<bool> {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut all_ok = true;
    let mut count = 0;

    if cli.stems.is_empty() {
        for line in io::stdin().lock().lines() {
            let line = line?;
            // Tolerate blank lines and a byte order mark in piped input.
            let stem = line.trim_start_matches('\u{feff}').trim();
            if stem.is_empty() {
                continue;
            }
            all_ok &= emit(&mut out, cli, stem, count)?;
            count += 1;
        }
    } else {
        for stem in &cli.stems {
            all_ok &= emit(&mut out, cli, stem, count)?;
            count += 1;
        }
    }

    if cli.json {
        out.write_all(if count == 0 { b"[]\n" } else { b"\n]\n" })?;
    }
    out.flush()?;
    Ok(all_ok)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.stems.is_empty() && io::stdin().is_terminal() {
        eprint!("{}", Cli::command().render_help());
        return ExitCode::from(2);
    }
    match run(&cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("prakrit-noun: {e}");
            ExitCode::from(2)
        }
    }
}
