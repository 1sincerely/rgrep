use std::{env, process::ExitCode};

fn main() -> ExitCode{
    let mut args = env::args();
    let loc = (args.next(), args.next(), args.next());
    
    let (Some(query), Some(filename)) = (loc.1, loc.2) else {
        eprintln!("Usage: rgrep <query> <filename>");
        return ExitCode::FAILURE
    };

    println!("{query} {filename}");

    ExitCode::SUCCESS
}
