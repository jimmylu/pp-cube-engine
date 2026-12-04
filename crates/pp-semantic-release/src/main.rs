//! `ppcube-release`: check the assets of a business line, or release them.

use std::process::ExitCode;

use pp_semantic_release::{build, publish, read_assets, Directory, ReleaseError};

const USAGE: &str = "\
usage:
  ppcube-release check   --repository <directory> --line <business line>
  ppcube-release release --repository <directory> --line <business line> --version <version>

check    reads <line>/assets, validates the assets and projects them; writes nothing.
release  does the same and writes <line>/releases/<version> and <line>/models/<version>.
";

struct Arguments {
    command: String,
    repository: String,
    line: String,
    version: Option<String>,
}

fn arguments() -> Result<Arguments, String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or("a command is expected")?;
    let (mut repository, mut line, mut version) = (None, None, None);
    while let Some(flag) = args.next() {
        let slot = match flag.as_str() {
            "--repository" => &mut repository,
            "--line" => &mut line,
            "--version" => &mut version,
            other => return Err(format!("`{other}` is not an option")),
        };
        if slot.is_some() {
            return Err(format!("`{flag}` is given twice"));
        }
        *slot = Some(args.next().ok_or(format!("`{flag}` needs a value"))?);
    }
    let needs_version = match command.as_str() {
        "check" => false,
        "release" => true,
        other => return Err(format!("`{other}` is not a command")),
    };
    if needs_version != version.is_some() {
        return Err(if needs_version {
            "`release` needs `--version`".to_owned()
        } else {
            "`check` takes no `--version`".to_owned()
        });
    }
    Ok(Arguments {
        command,
        repository: repository.ok_or("`--repository` is expected")?,
        line: line.ok_or("`--line` is expected")?,
        version,
    })
}

fn run(arguments: &Arguments) -> Result<String, ReleaseError> {
    let repository = Directory::new(&arguments.repository);
    let assets = read_assets(&repository, &arguments.line)?;
    // A check builds the release it would write, under a name it never writes.
    let version = arguments.version.as_deref().unwrap_or("check");
    let release = build(version, &assets)?;
    if arguments.command == "check" {
        return Ok(format!(
            "ok: {} assets, model {}",
            assets.len(),
            release.model_digest
        ));
    }
    publish(&repository, &arguments.line, &release)?;
    Ok(format!(
        "released {}/{}: {} assets, model {}",
        arguments.line,
        release.version,
        assets.len(),
        release.model_digest
    ))
}

fn main() -> ExitCode {
    let arguments = match arguments() {
        Ok(arguments) => arguments,
        Err(message) => {
            eprintln!("{message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&arguments) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
