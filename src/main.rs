mod config;

use std::process::ExitCode;

fn main() -> ExitCode {
    match config::charger() {
        Ok(sources) => {
            for source in sources {
                println!("{} = {}", source.modele, source.repertoire.display());
            }
            ExitCode::SUCCESS
        }
        Err(erreur) => {
            eprintln!("{erreur}");
            ExitCode::FAILURE
        }
    }
}
