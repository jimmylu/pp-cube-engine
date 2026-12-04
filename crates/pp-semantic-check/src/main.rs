//! `ppcube-check`: the data checks of a business line's assets.

use std::path::Path;
use std::process::ExitCode;

use pp_semantic_check::{plan, run, Outcome, Report};
use pp_semantic_execute::Connections;
use pp_semantic_model::Period;
use pp_semantic_release::{assets_digest, catalogue, read_assets, Directory};

const USAGE: &str = "\
usage:
  ppcube-check plan --repository <directory> --line <business line> --from <day> --to <day>
  ppcube-check run  --repository <directory> --line <business line> --from <day> --to <day>
                    --connections <file> --report <file>

plan  prints the checks and the Cube queries they would ask; reaches no engine.
run   asks them on the engines of the connection file and writes the report.
      Exits with 0 when every check ran and passed.
A day is written 2026-01-31. Checks that read data by time read these days.
";

struct Arguments {
    repository: String,
    line: String,
    period: Period,
    connections: Option<String>,
    report: Option<String>,
}

fn day(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
        && (1..=12).contains(&text[5..7].parse::<u8>().unwrap_or(0))
        && (1..=31).contains(&text[8..10].parse::<u8>().unwrap_or(0))
}

fn arguments() -> Result<Arguments, String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or("a command is expected")?;
    let mut values: [Option<String>; 6] = Default::default();
    const FLAGS: [&str; 6] = [
        "--repository",
        "--line",
        "--from",
        "--to",
        "--connections",
        "--report",
    ];
    while let Some(flag) = args.next() {
        let at = FLAGS
            .iter()
            .position(|known| *known == flag)
            .ok_or(format!("`{flag}` is not an option"))?;
        if values[at].is_some() {
            return Err(format!("`{flag}` is given twice"));
        }
        values[at] = Some(args.next().ok_or(format!("`{flag}` needs a value"))?);
    }
    let [repository, line, from, to, connections, report] = values;
    let running = match command.as_str() {
        "plan" => false,
        "run" => true,
        other => return Err(format!("`{other}` is not a command")),
    };
    if running != connections.is_some() || running != report.is_some() {
        return Err(if running {
            "`run` needs `--connections` and `--report`".to_owned()
        } else {
            "`plan` takes no `--connections` and no `--report`".to_owned()
        });
    }
    let from = from.ok_or("`--from` is expected")?;
    let to = to.ok_or("`--to` is expected")?;
    if !day(&from) || !day(&to) {
        return Err("a day is written as 2026-01-31".to_owned());
    }
    if from > to {
        return Err("`--from` is after `--to`".to_owned());
    }
    Ok(Arguments {
        repository: repository.ok_or("`--repository` is expected")?,
        line: line.ok_or("`--line` is expected")?,
        period: Period { from, to },
        connections,
        report,
    })
}

fn work(arguments: &Arguments) -> Result<bool, String> {
    let repository = Directory::new(&arguments.repository);
    let assets = read_assets(&repository, &arguments.line).map_err(|error| error.to_string())?;
    let catalogue = catalogue(&assets).map_err(|error| error.to_string())?;
    let plan = plan(&catalogue, &arguments.period).map_err(|findings| {
        let lines: Vec<String> = findings.iter().map(ToString::to_string).collect();
        lines.join("\n")
    })?;
    let (Some(connections), Some(report)) = (&arguments.connections, &arguments.report) else {
        for check in &plan.checks {
            println!("{}\n  {}", check.id, check.about);
            if let Some(reason) = &check.not_planned {
                println!("  not asked: {reason}");
            }
            for question in &check.questions {
                println!("  on {}: {}", question.data_source, question.query);
            }
        }
        println!("{} checks", plan.checks.len());
        return Ok(true);
    };
    let connections =
        Connections::load(Path::new(connections)).map_err(|error| error.to_string())?;
    let result = Report::new(
        assets_digest(&assets),
        arguments.period.clone(),
        run(&plan, &connections),
    );
    std::fs::write(report, result.to_json()).map_err(|error| {
        format!(
            "the report `{report}` could not be written: {}",
            error.kind()
        )
    })?;
    for check in &result.checks {
        match check.outcome {
            Outcome::Passed => {}
            Outcome::Failed => eprintln!("failed   {}: {}", check.id, check.detail),
            Outcome::NotRun => eprintln!("not run  {}: {}", check.id, check.detail),
        }
    }
    println!(
        "{} passed, {} failed, {} not run; the report is in {report}",
        result.passed, result.failed, result.not_run
    );
    Ok(result.all_passed())
}

fn main() -> ExitCode {
    let arguments = match arguments() {
        Ok(arguments) => arguments,
        Err(message) => {
            eprintln!("{message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match work(&arguments) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
