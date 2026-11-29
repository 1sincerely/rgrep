use std::{env, process::ExitCode};

fn main() -> ExitCode{
    let mut args = env::args();
    args.next(); // skipping first arg with filename
    
    let Some(query) = args.next() else {
        eprintln!("Usage: rgrep <query> <filename>");
        return ExitCode::FAILURE
    };
    let Some(filename) = args.next() else {
        eprintln!("Usage: rgrep <query> <filename>");
        return ExitCode::FAILURE
    };

    println!("{query} {filename}");
    ExitCode::SUCCESS
}
