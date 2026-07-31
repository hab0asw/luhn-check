//! Command line front end for the Luhn check digit tool.

mod cli;
mod luhn;

use std::process::ExitCode;

use cli::{parse, CliError, Command};
use luhn::{check_digit, is_valid, parse_digits, render};

fn run(command: Command) -> ExitCode {
    match command {
        Command::Check(raw) => match parse_digits(&raw) {
            Ok(digits) if is_valid(&digits) => {
                println!("valid: {raw}");
                ExitCode::SUCCESS
            }
            Ok(_) => {
                println!("invalid: {raw}");
                ExitCode::from(1)
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(2)
            }
        },
        Command::Generate(raw) => match parse_digits(&raw) {
            Ok(payload) => {
                let mut digits = payload.clone();
                digits.push(check_digit(&payload));
                println!("{}", render(&digits));
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(2)
            }
        },
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse(&args) {
        Ok(command) => run(command),
        Err(CliError::HelpRequested) => {
            println!("{}", CliError::HelpRequested);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}
