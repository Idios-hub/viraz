#![forbid(unsafe_code)]

use std::{env, process::ExitCode};

use viraz_host::status::HostStatus;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("help");

    match command {
        "help" | "--help" if args.len() <= 1 => {
            print_help();
            ExitCode::SUCCESS
        }
        "version" | "--version" if args.len() == 1 => {
            println!("viraz {}", HostStatus::current().version());
            ExitCode::SUCCESS
        }
        "status" if args.len() == 1 => {
            println!("{}", HostStatus::current().to_text());
            ExitCode::SUCCESS
        }
        "status" if args.len() == 2 && args[1] == "--json" => {
            println!("{}", HostStatus::current().to_json());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Unknown command or arguments.");
            eprintln!();
            print_help();
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!(
        concat!(
            "Viraz — local assistant host foundation\n\n",
            "Usage:\n",
            "  viraz help\n",
            "  viraz version\n",
            "  viraz status [--json]\n\n",
            "The current build does not launch Nodecode or enable model-driven sessions."
        )
    );
}
