mod config;

use std::process::ExitCode;

fn main() -> ExitCode {
    match config::load() {
        Ok(sources) => {
            for source in sources {
                println!("{} = {}", source.model, source.directory.display());
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
