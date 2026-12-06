//! `ppcube-metric`: plan or compute a query by business metric on a release.

use std::io::Read;
use std::process::ExitCode;

use pp_semantic_compute::{compute, ComputeError, Snapshot};
use pp_semantic_execute::Connections;
use pp_semantic_metric::{parse, plan};
use pp_semantic_release::Directory;

const USAGE: &str = "\
usage:
  ppcube-metric plan    --repository <directory> --line <business line> --version <version>
                        --query <file>
  ppcube-metric compute --repository <directory> --line <business line> --version <version>
                        --query <file> --connections <file>

plan     prints how the query would be answered; reaches no engine.
compute  runs it on the engine of the connection file and prints the answer with its basis.
The query is JSON, by business metric; `-` reads it from standard input.
A query that is refused is printed as JSON on the error stream, with exit 1.
";

const FLAGS: [&str; 5] = [
    "--repository",
    "--line",
    "--version",
    "--query",
    "--connections",
];

struct Arguments {
    values: [String; 4],
    connections: Option<String>,
}

fn arguments() -> Result<Arguments, String> {
    let mut args = std::env::args().skip(1);
    let compute = match args.next().ok_or("a command is expected")?.as_str() {
        "plan" => false,
        "compute" => true,
        other => return Err(format!("`{other}` is not a command")),
    };
    let mut values: [Option<String>; 5] = Default::default();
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
    let [repository, line, version, query, connections] = values;
    if compute != connections.is_some() {
        return Err(if compute {
            "`compute` needs `--connections`".to_owned()
        } else {
            "`plan` takes no `--connections`".to_owned()
        });
    }
    Ok(Arguments {
        values: [
            repository.ok_or("`--repository` is expected")?,
            line.ok_or("`--line` is expected")?,
            version.ok_or("`--version` is expected")?,
            query.ok_or("`--query` is expected")?,
        ],
        connections,
    })
}

/// What went wrong, as text for the error stream: a refusal as JSON.
fn told(error: &ComputeError) -> String {
    match error {
        ComputeError::Refused(refusal) => {
            serde_json::to_string_pretty(refusal).unwrap_or_else(|_| refusal.to_string())
        }
        other => other.to_string(),
    }
}

fn run(arguments: &Arguments) -> Result<String, String> {
    let [repository, line, version, query] = &arguments.values;
    let text = if query == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| format!("The query cannot be read: {}", error.kind()))?;
        text
    } else {
        std::fs::read_to_string(query)
            .map_err(|error| format!("The query `{query}` cannot be read: {}", error.kind()))?
    };
    let refused = |refusal| told(&ComputeError::Refused(refusal));
    let query = parse(&text).map_err(refused)?;
    let snapshot =
        Snapshot::open(&Directory::new(repository), line, version).map_err(|error| told(&error))?;
    let Some(connections) = &arguments.connections else {
        let plan = plan(&snapshot.bindings, &query).map_err(refused)?;
        let mut text = serde_json::to_string_pretty(&plan).unwrap_or_default();
        text.push('\n');
        return Ok(text);
    };
    let connections =
        Connections::load(std::path::Path::new(connections)).map_err(|error| error.to_string())?;
    compute(&snapshot, &query, &connections)
        .map(|answer| answer.to_json())
        .map_err(|error| told(&error))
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
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
