//! Minimal command-line interface for the Patronus Ai helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Patronus Ai v4.2.13 - Windows helper\n\
     \n\
     USAGE:\n\
         patronus-ai-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Patronus Ai\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Patronus Ai and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
