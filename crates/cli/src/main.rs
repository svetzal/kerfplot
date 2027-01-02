//! Kerfplot's file and terminal boundary.
mod cnc;

use clap::{Args, CommandFactory, Parser, Subcommand, ValueEnum};
use kerfplot_core::{Job, Plan, plan};
use serde_json::json;
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

const NOTICE: &str = "Experimental Snapmaker output. Presets are unverified. Check cutter, feeds, work origin, clearances, fixtures and machine limits independently.";

#[derive(Parser)]
#[command(
    version,
    about = "Plan CNC toolpaths offline. Dimensions in mm and feeds in mm/min.",
    after_help = "Example: kerfplot cnc face --machine snapmaker-a350-200w --origin center --width 100 --length 200 --depth 1 --json > face.json"
)]
struct Cli {
    /// Emit data or a structured error as JSON.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// List available operations, units and experimental presets.
    Capabilities,
    /// Plan a cut. With --json, emit a reusable job document.
    #[command(subcommand)]
    Cnc(cnc::Cut),
    /// Read a JSON job from a path or - for standard input.
    #[command(subcommand)]
    Job(Action),
}

#[derive(Subcommand)]
enum Action {
    /// Validate a job with the planner.
    Check { input: PathBuf },
    /// Summarize a job. With --json, include all motions.
    Plan { input: PathBuf },
    /// Preview a job as SVG. Writes a new file with --apply.
    Preview(Destination),
    /// Export experimental Snapmaker G-code. Writes a new file with --apply.
    Export(Destination),
}
#[derive(Args)]
struct Destination {
    input: PathBuf,
    /// New file to create. Existing files are never overwritten.
    #[arg(short, long)]
    output: PathBuf,
    /// Create the file after validation.
    #[arg(long)]
    apply: bool,
}

#[derive(Debug)]
struct Failure(&'static str, String);
type Response = Result<String, Failure>;

fn read(input: &Path) -> io::Result<String> {
    if input.as_os_str() == "-" {
        let mut s = String::new();
        io::stdin().read_to_string(&mut s).map(|_| s)
    } else {
        fs::read_to_string(input)
    }
}

fn save(path: &Path, content: Option<&str>) -> io::Result<()> {
    if let Some(text) = content {
        let mut file = File::create_new(path)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    } else if path.try_exists()? {
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "File exists. Choose a new destination.",
        ))
    } else {
        Ok(())
    }
}

fn output(
    moves: usize,
    dest: Destination,
    render: Result<String, String>,
    json: bool,
    save: impl FnOnce(&Path, Option<&str>) -> io::Result<()>,
) -> Response {
    let content = render.map_err(|e| Failure("invalid_output", e))?;
    let path = dest.output;
    save(&path, dest.apply.then_some(&content))
        .map_err(|e| Failure("write_failed", format!("{}: {e}", path.display())))?;
    if json {
        Ok(json!({"output":path.to_string_lossy(),"written":dest.apply,"bytes":content.len(),"moves":moves,"notice":NOTICE}).to_string())
    } else {
        let verb = if dest.apply {
            "Created"
        } else {
            "Would create"
        };
        let hint = if dest.apply {
            ""
        } else {
            " Run again with --apply to write it."
        };
        Ok(format!(
            "{verb} {} ({} bytes, {} moves).{hint}",
            path.display(),
            content.len(),
            moves
        ))
    }
}

fn capabilities(json: bool) -> String {
    let cmd = Cli::command();
    let operations: Vec<_> = cmd
        .find_subcommand("cnc")
        .expect("Cnc subcommand defined above")
        .get_subcommands()
        .map(|c| c.get_name())
        .collect();
    let machines: Vec<_> = cnc::Machine::value_variants()
        .iter()
        .filter_map(|m| {
            m.to_possible_value().map(|v| {
                let (feed, entry) = m.feeds();
                json!({"name":v.get_name(),"feed":feed,"entry_feed":entry})
            })
        })
        .collect();
    if json {
        json!({"part_document":{"version":1,"extension":"kerfplot","shared":["tool_diameter","clearance"]},"operations":operations,"entry":{"slot":"ramp","default":"helix","plunge_requires":"plunge_capable"},"machines":machines,"units":"mm","feed_units":"mm/min","outputs":["svg","snapmaker-gcode"],"notice":NOTICE}).to_string()
    } else {
        let names: Vec<_> = machines.iter().filter_map(|m| m["name"].as_str()).collect();
        format!(
            "Operations: {}\nFeed presets: {}\nOutputs: SVG, Snapmaker G-code\n{NOTICE}",
            operations.join(", "),
            names.join(", ")
        )
    }
}

fn run(
    cli: Cli,
    read: impl FnOnce(&Path) -> io::Result<String>,
    save: impl FnOnce(&Path, Option<&str>) -> io::Result<()>,
) -> Response {
    let action = match cli.command {
        Command::Capabilities => return Ok(capabilities(cli.json)),
        Command::Cnc(cut) => return report(cut.job(), cli.json),
        Command::Job(action) => action,
    };
    let input = match &action {
        Action::Check { input }
        | Action::Plan { input }
        | Action::Preview(Destination { input, .. })
        | Action::Export(Destination { input, .. }) => input,
    };
    let contents =
        read(input).map_err(|e| Failure("read_failed", format!("{}: {e}", input.display())))?;
    if let Ok(program) = serde_json::from_str::<kerfplot_core::Program>(&contents) {
        let path = kerfplot_output::compile(&program).map_err(|e| Failure("invalid_output", e))?;
        let n = path.moves().len();
        return match action {
            Action::Preview(d) => output(n, d, Ok(path.svg()), cli.json, save),
            Action::Export(d) => output(n, d, Ok(path.gcode()), cli.json, save),
            Action::Plan { .. } if cli.json => {
                encode(&json!({"program":program,"moves":path.moves()}))
            }
            _ if cli.json => encode(&json!({"valid":true,"moves":n,"notice":NOTICE})),
            _ => Ok(format!(
                "{} operations, {n} moves. {NOTICE}",
                program.operations.len()
            )),
        };
    }
    let job = serde_json::from_str(&contents).map_err(|e| Failure("invalid_job", e.to_string()))?;
    let planned = plan(job).map_err(|e| Failure("invalid_job", e))?;
    match action {
        Action::Preview(d) => output(
            planned.moves.len(),
            d,
            kerfplot_output::svg(&planned),
            cli.json,
            save,
        ),
        Action::Export(d) => output(
            planned.moves.len(),
            d,
            kerfplot_output::gcode(&planned),
            cli.json,
            save,
        ),
        Action::Check { .. } | Action::Plan { .. } => {
            kerfplot_output::validate(&planned).map_err(|e| Failure("invalid_output", e))?;
            if !cli.json {
                return summary(&planned);
            }
            if matches!(action, Action::Plan { .. }) {
                encode(&planned)
            } else {
                Ok(json!({"valid":true,"moves":planned.moves.len(),"notice":NOTICE}).to_string())
            }
        }
    }
}

fn encode(value: &impl serde::Serialize) -> Response {
    serde_json::to_string(value).map_err(|e| Failure("serialization_failed", e.to_string()))
}

fn report(job: Job, json: bool) -> Response {
    let planned = plan(job).map_err(|e| Failure("invalid_job", e))?;
    kerfplot_output::validate(&planned).map_err(|e| Failure("invalid_output", e))?;
    if json {
        encode(&planned.job)
    } else {
        summary(&planned)
    }
}

fn summary(plan: &Plan) -> Response {
    let j = plan.job;
    Ok(format!(
        "{} moves, {:?} origin, {} mm depth, {} mm cutter, {} mm/min feed.\n{}",
        plan.moves.len(),
        j.origin,
        j.depth,
        j.tool_diameter,
        j.feed,
        encode(&j)?
    ))
}

fn error_json(code: &str, message: &str) -> String {
    json!({"error":{"code":code,"message":message}}).to_string()
}

fn main() -> ExitCode {
    let cli = Cli::try_parse().unwrap_or_else(|e| {
        if e.use_stderr() && std::env::args_os().any(|s| s == "--json") {
            println!("{}", error_json("invalid_arguments", &e.to_string()));
            std::process::exit(2);
        }
        e.exit()
    });
    let json = cli.json;
    if !matches!(cli.command, Command::Capabilities) {
        eprintln!("{NOTICE}");
    }
    match run(cli, read, save) {
        Ok(s) => {
            println!("{s}");
            ExitCode::SUCCESS
        }
        Err(Failure(code, msg)) => {
            if json {
                println!("{}", error_json(code, &msg));
            } else {
                eprintln!("{msg}");
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn invoke(command: &str) -> Response {
        run(
            Cli::try_parse_from(command.split_whitespace()).unwrap(),
            |_| panic!("unexpected input"),
            |_, _| panic!("unexpected file"),
        )
    }

    #[test]
    fn presets_resolve_to_portable_jobs() {
        for (kind, args, step) in [
            ("face", "--origin center --length 30 --width 10", 1.0),
            (
                "wasteboard",
                "--origin lower-left --length 30 --width 10",
                1.0,
            ),
            ("drill", "--diameter 5", 0.3),
            (
                "grid",
                "--columns 2 --rows 2 --pitch-x 10 --pitch-y 12 --diameter 5 --origin center",
                0.3,
            ),
            (
                "slot",
                "--origin lower-left --length 10 --axis vertical",
                1.0,
            ),
            ("m4", "--countersink-depth 1", 0.3),
        ] {
            let result = invoke(&format!(
                "kerfplot cnc {kind} {args} --machine snapmaker-a350-200w --depth 2 --json"
            ))
            .unwrap();
            let job: Job = serde_json::from_str(&result).unwrap();
            assert_eq!(
                (job.feed, job.entry_feed, job.plunge_feed, job.step_down),
                (600., 300., 30., step)
            );
            let doc = serde_json::to_value(job).unwrap();
            assert_eq!(doc["operation"]["kind"], kind);
            assert_eq!(doc["entry"], if kind == "slot" { "ramp" } else { "helix" });
            assert!(plan(job).is_ok());
        }
    }
    #[test]
    fn plunge_requires_both_flags() {
        let cmd =
            "kerfplot cnc drill --diameter 3.175 --machine snapmaker-a350-200w --depth 1 --json";
        for flags in [
            "",
            "--entry plunge",
            "--plunge-capable",
            "--entry helix --plunge-capable",
        ] {
            assert!(invoke(&format!("{cmd} {flags}")).is_err());
        }
        let result = invoke(&format!("{cmd} --entry plunge --plunge-capable")).unwrap();
        let job: Job = serde_json::from_str(&result).unwrap();
        assert!(job.plunge_capable);
        assert_eq!(job.entry, kerfplot_core::Entry::Plunge);
    }
    #[test]
    fn facing_pitch_is_independent_of_layer_depth() {
        let cmd = "kerfplot cnc face --machine snapmaker-a350-200w --origin center --width 10 --length 5 --depth 1 --json";
        let count = |args: &str| {
            let result = invoke(&format!("{cmd} {args}")).unwrap();
            let job: Job = serde_json::from_str(&result).unwrap();
            plan(job).unwrap().moves.len()
        };
        assert!(count("--helix-pitch 0.1") > count(""));
        assert!(invoke(&format!("{cmd} --helix-pitch 0")).is_err());
    }
    #[test]
    fn low_power_preset_accepts_explicit_feed_overrides() {
        let cmd = "kerfplot cnc drill --diameter 5 --machine snapmaker-a350-50w --depth 2";
        let text = invoke(cmd).unwrap();
        assert!(text.contains("400 mm/min"));
        let result = invoke(&format!("{cmd} --json --feed 175 --step-down 0.2")).unwrap();
        let job: Job = serde_json::from_str(&result).unwrap();
        assert_eq!((job.feed, job.entry_feed, job.step_down), (175., 100., 0.2));
    }
    #[test]
    fn invalid_jobs_are_rejected_before_export() {
        let e =
            invoke("kerfplot cnc drill --diameter 1 --machine snapmaker-a350-50w --depth 1 --json")
                .unwrap_err();
        let response: Value = serde_json::from_str(&error_json(e.0, &e.1)).unwrap();
        assert_eq!(response["error"]["code"], "invalid_job");
    }
    #[test]
    fn facing_requires_explicit_origin() {
        let cmd = "kerfplot cnc face --machine snapmaker-a350-50w --width 30 --length 20 --depth 1";
        assert!(
            Cli::try_parse_from(cmd.split_whitespace())
                .err()
                .unwrap()
                .to_string()
                .contains("--origin")
        );
    }
    #[test]
    fn discovery_describes_supported_cuts_and_presets() {
        let caps: Value =
            serde_json::from_str(&invoke("kerfplot capabilities --json").unwrap()).unwrap();
        assert!(
            caps["operations"]
                .as_array()
                .unwrap()
                .contains(&json!("face"))
        );
        assert_eq!(caps["machines"][0]["name"], "snapmaker-a350-50w");
        assert!(
            invoke("kerfplot capabilities")
                .unwrap()
                .contains("snapmaker-a350-200w")
        );
    }
    #[test]
    fn one_job_drives_check_plan_preview_and_export() {
        let job=invoke("kerfplot cnc slot --machine snapmaker-a350-200w --depth 1 --origin center --length 10 --json").unwrap();
        let execute = |args: &str| {
            let cli = Cli::try_parse_from(format!("kerfplot --json job {args}").split_whitespace())
                .unwrap();
            let mut artifact = None;
            let report = run(
                cli,
                |_| Ok(job.clone()),
                |path, text| {
                    artifact = text.map(|s| (path.to_path_buf(), s.to_owned()));
                    Ok(())
                },
            )
            .unwrap();
            (serde_json::from_str::<Value>(&report).unwrap(), artifact)
        };
        let (check, _) = execute("check -");
        let (plan, _) = execute("plan job.json");
        assert_eq!(check["valid"], true);
        assert_eq!(check["moves"], plan["moves"].as_array().unwrap().len());
        for (cmd, file, signature) in [
            ("export", "slot.cnc", "G21"),
            ("preview", "slot.svg", "<svg"),
        ] {
            let args = format!("{cmd} - --output {file}");
            let (dry, none) = execute(&args);
            assert!(none.is_none());
            assert_eq!(dry["written"], false);
            let (written, artifact) = execute(&format!("{args} --apply"));
            let (path, text) = artifact.unwrap();
            assert_eq!(path, Path::new(file));
            assert!(text.contains(signature));
            assert_eq!(dry["bytes"], text.len());
            assert_eq!(written["written"], true);
        }
    }
    #[test]
    fn invalid_input_cannot_be_exported() {
        let cli = Cli::try_parse_from(
            "kerfplot job export - --output job.cnc --apply".split_whitespace(),
        )
        .unwrap();
        let err = run(cli, |_| Ok("{}".into()), |_, _| panic!("unexpected export")).unwrap_err();
        assert_eq!(err.0, "invalid_job");
    }
}
