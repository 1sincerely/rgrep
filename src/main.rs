use std::{env, process::ExitCode, fs::read_to_string};

fn main() -> ExitCode{
    let mut args = env::args();
    let loc = (args.next(), args.next(), args.next());
    
    let (Some(query), Some(filename)) = (loc.1, loc.2) else {
        eprintln!("Usage: rgrep <query> <filename>");
        return ExitCode::FAILURE
    };

    //println!("{query} {filename}");

    let content = match read_to_string(&filename) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("Failed to read a file '{}': {}", filename, err);
            return ExitCode::FAILURE
        }
    };

    //println!("{content}");
    ExitCode::SUCCESS
}
