use anyhow::{Context, Result, bail};
use lemmakit::Project;
use std::process::ExitCode;

const HELP: &str = "LemmaKit | Rust to Lean verification

Usage: lemmakit COMMAND CONFIG [--write | BASE [--json]]

  validate Check inventory and Rust coverage offline (no extraction or Lean replay)
  doctor   Check inventory and proof prerequisites
  model    Regenerate in isolation and compare (--write installs generated files)
  build    Check model freshness and build the Lean module
  audit    Build and inspect compiled theorems, print JSON
  ledger   Repeat audit and check ledger.json (--write updates it)
  compare  Verify ledger and report changes against Git revision BASE [--json]

Exit 0 success, 1 check or tool failure, 2 invalid usage, 3 differences.
Use only with trusted projects. --write replaces owned outputs.";

fn run(args: &[String]) -> Result<u8> {
    let [cmd, path, rest @ ..] = args else {
        return Ok(2);
    };
    let write = rest == ["--write"];
    if !(match cmd.as_str() {
        "model" | "ledger" => rest.is_empty() || write,
        "compare" => {
            rest.first()
                .is_some_and(|base| !base.is_empty() && !base.starts_with('-'))
                && (rest.len() == 1 || rest[1..] == ["--json"])
        }
        "validate" | "doctor" | "build" | "audit" => rest.is_empty(),
        _ => false,
    }) {
        return Ok(2);
    }
    let p = Project::open(path).with_context(|| format!("validating {path}"))?;
    match cmd.as_str() {
        "validate" => (),
        "doctor" => p.doctor()?,
        "model" => p.model(write)?,
        "build" => p.build()?,
        "audit" => print!("{}", p.audit()?.render()?),
        "ledger" => {
            p.ledger(write)?;
        }
        "compare" => {
            let changes = p.compare_report(&rest[0])?;
            if rest.len() == 2 {
                println!("{}", serde_json::to_string(&changes)?);
            } else {
                for c in &changes {
                    eprintln!("{c}");
                }
            }
            if !changes.is_empty() {
                return Ok(3);
            }
        }
        _ => bail!("unknown command"),
    }
    Ok(0)
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] || args == ["-h"] || args == ["help"] {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(2) => {
            eprintln!("{HELP}");
            ExitCode::from(2)
        }
        Ok(n) => ExitCode::from(n),
        Err(e) => {
            eprintln!("lemmakit: {e:#}");
            ExitCode::FAILURE
        }
    }
}
