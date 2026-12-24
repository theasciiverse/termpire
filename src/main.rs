use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use termforge::Engine;
use termpire::app::App;
use termpire::clock::{seed_from_clock, unix_now};
use termpire::store::Store;

const USAGE: &str = "\
TERMPIRE - a bullet-heaven survivor game for your terminal

USAGE:
    termpire [--save <PATH>]

OPTIONS:
    --save <PATH>    Use a specific save file
    -h, --help       Show this help
    -V, --version    Show the version

ENVIRONMENT:
    TERMPIRE_SAVE              Save file path when --save is not given
    XDG_STATE_HOME             Base for the default save location
    LOG_LEVEL=info|debug       Write a session log to stderr
    TERMPIRE_FPS=30            Fewer frames, for a slow connection (default: 60)
    NO_COLOR                   Disable colors
    TERMFORGE_GPU=1            Draw with the GPU if there is one (default: CPU)
    TERMFORGE_RESOLUTION=hd    Finer 2×2 cells (default: half blocks)
    TERMFORGE_GRAPHICS=auto    Pictures in Ghostty/Kitty/WezTerm (default: text cells)
    TERMFORGE_DEBUG=1          Start with the F3 engine debug overlay visible
    TERMFORGE_LOG=1|<PATH>     Write engine diagnostics (startup, backend, exit stats)
";

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Run(Option<PathBuf>),
    Help,
    Version,
}

fn main() -> ExitCode {
    set_engine_defaults();
    let command = match parse_args(env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("termpire: {error}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    match command {
        Command::Help => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Command::Run(save_path) => {
            let store = save_path.map_or_else(Store::from_env, Store::new);
            match run(store) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("termpire: {error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut save_path = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--save" => {
                let path = args
                    .next()
                    .ok_or_else(|| "--save needs a path".to_string())?;
                if path.is_empty() {
                    return Err("--save needs a non-empty path".to_string());
                }
                save_path = Some(PathBuf::from(path));
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Command::Run(save_path))
}

/// Text cells in any terminal unless asked otherwise. The engine only reads
/// these variables, so this is where our defaults go.
fn set_engine_defaults() {
    for (name, legacy, value) in [
        ("TERMFORGE_GPU", "HATCHWICK_GPU", "0"),
        ("TERMFORGE_RESOLUTION", "HATCHWICK_RESOLUTION", "half"),
        ("TERMFORGE_GRAPHICS", "HATCHWICK_GRAPHICS", "cell"),
    ] {
        let unset = |name| env::var_os(name).is_none_or(|v| v.is_empty());
        if unset(name) && unset(legacy) {
            // SAFETY: the first thing the program does, with one thread.
            unsafe { env::set_var(name, value) };
        }
    }
}

fn run(store: Store) -> Result<(), Box<dyn Error>> {
    let now = unix_now();
    let mut app = App::new(store, now, seed_from_clock(now));
    let result = {
        let mut engine = Engine::start()?;
        engine.run_game(&mut app)
    };
    result?;
    if let Some(warning) = app.exit_warning() {
        eprintln!("termpire: {warning}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        parse_args(args.iter().map(|arg| (*arg).to_string()))
    }

    #[test]
    fn parses_cli_arguments() {
        assert_eq!(parse(&[]), Ok(Command::Run(None)));
        assert_eq!(
            parse(&["--save", "hero.save"]),
            Ok(Command::Run(Some(PathBuf::from("hero.save"))))
        );
        assert_eq!(parse(&["--help"]), Ok(Command::Help));
        assert_eq!(parse(&["-V"]), Ok(Command::Version));
        assert!(parse(&["--save"]).is_err());
        assert!(parse(&["--wat"]).is_err());
    }
}
