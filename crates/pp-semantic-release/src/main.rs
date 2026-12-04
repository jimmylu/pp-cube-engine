//! `ppcube-release`: check the assets of a business line, or release them.

use std::process::ExitCode;

use pp_semantic_release::{build_checked, publish, read_assets, Checks, Directory, ReleaseError};

const USAGE: &str = "\
usage:
  ppcube-release check   --repository <directory> --line <business line>
  ppcube-release release --repository <directory> --line <business line> --version <version>
                         [--checks <report>] [--require-checks]

check    reads <line>/assets, validates the assets and projects them; writes nothing.
release  does the same and writes <line>/releases/<version> and <line>/models/<version>.
         --checks keeps a report of ppcube-check with the release; it has to be of
         these asset files. --require-checks releases only with a report in which
         every check ran and passed.
";

struct Arguments {
    command: String,
    repository: String,
    line: String,
    version: Option<String>,
    checks: Option<String>,
    require_checks: bool,
}

fn arguments() -> Result<Arguments, String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or("a command is expected")?;
    let (mut repository, mut line, mut version, mut checks) = (None, None, None, None);
    let mut require_checks = false;
    while let Some(flag) = args.next() {
        let slot = match flag.as_str() {
            "--repository" => &mut repository,
            "--line" => &mut line,
            "--version" => &mut version,
            "--checks" => &mut checks,
            "--require-checks" if !require_checks => {
                require_checks = true;
                continue;
            }
            "--require-checks" => return Err("`--require-checks` is given twice".to_owned()),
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
    if !needs_version && (checks.is_some() || require_checks) {
        return Err("`check` takes no report of the data checks".to_owned());
    }
    Ok(Arguments {
        command,
        repository: repository.ok_or("`--repository` is expected")?,
        line: line.ok_or("`--line` is expected")?,
        version,
        checks,
        require_checks,
    })
}

fn run(arguments: &Arguments) -> Result<String, ReleaseError> {
    let repository = Directory::new(&arguments.repository);
    let assets = read_assets(&repository, &arguments.line)?;
    // A check builds the release it would write, under a name it never writes.
    let version = arguments.version.as_deref().unwrap_or("check");
    let report = match &arguments.checks {
        // The path is the caller's own; what the file holds is not repeated.
        Some(path) => Some(std::fs::read_to_string(path).map_err(|error| {
            ReleaseError::Checks(format!(
                "The report of the data checks `{path}` cannot be read: {}",
                error.kind()
            ))
        })?),
        None => None,
    };
    let checks = Checks {
        report: report.as_deref(),
        required: arguments.require_checks,
    };
    let release = build_checked(version, &assets, &checks)?;
    if arguments.command == "check" {
        return Ok(format!(
            "ok: {} assets, model {}",
            assets.len(),
            release.model_digest
        ));
    }
    publish(&repository, &arguments.line, &release)?;
    let checks = match release.checks {
        Some(counts) => format!(
            "data checks: {} passed, {} failed, {} not run",
            counts.passed, counts.failed, counts.not_run
        ),
        None => "no data checks".to_owned(),
    };
    Ok(format!(
        "released {}/{}: {} assets, model {}, {}",
        arguments.line,
        release.version,
        assets.len(),
        release.model_digest,
        checks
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
