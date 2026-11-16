//! Minimal command-line interface for the Wondershare Democreator Pro 8 helper binary.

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
    "Wondershare Democreator Pro 8 v3.7.8 - Windows helper\n\
     \n\
     USAGE:\n\
         wondershare-democreator-pro-8-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Wondershare Democreator Pro 8\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Wondershare Democreator Pro 8 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
