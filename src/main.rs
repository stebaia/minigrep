use minigrep::{Config, run};
use std::{path::PathBuf, process::ExitCode};
use clap::{Parser};


#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Parola da cercare
    query: String,

    /// File in cui cercare
    file_path: PathBuf,

    /// Ignora maiuscole e minuscole
    #[arg(short, long)]
    ignore_case: bool,

    /// Mostra il numero di riga
    #[arg(short = 'n', long)]
    line_numbers: bool,
}

impl From<Args> for Config {
    fn from(args: Args) -> Self {
        Config {
            query: args.query,
            file_path: args.file_path,
            ignore_case: args.ignore_case,
            line_numbers: args.line_numbers
        }
    }
    
}

fn main() -> ExitCode {

    let config = Config::from(Args::parse());

    match run(&config) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("Errore: {e}");
            ExitCode::from(2) // 2: errore vero
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_attaccati() {
        let args = Args::try_parse_from(["minigrep", "-in", "ciao", "f.txt"]).unwrap();
        assert!(args.ignore_case);
        assert!(args.line_numbers);
    }

    #[test]
    fn opzione_sconosciuta() {
        assert!(Args::try_parse_from(["minigrep", "-x", "ciao", "f.txt"]).is_err());
    }
}