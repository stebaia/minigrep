use std::fs;



pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
    pub line_numbers: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum MinigrepError {
    #[error("uso: minigrep [-i] [-n] <parola> <file>")]
    MissingArgs,
    #[error("opzione sconosciuta: {0}")]
    UnknownFlag(String),
    #[error("impossibile leggere {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, MinigrepError> {
        let mut ignore_case = false;
        let mut line_numbers = false;
        let mut positional = Vec::new();

        for arg in args.iter().skip(1) {
            match arg.as_str() {
                "-i" => ignore_case = true,
                "-n" => line_numbers = true,
                s if s.starts_with('-') => return Err(MinigrepError::UnknownFlag(s.to_string())),
                _ => positional.push(arg.clone()),
            }
        }

        let [query, file_path] = positional.as_slice() else {
            return Err(MinigrepError::MissingArgs);
        };

        // 4. costruisco il Config
        Ok(Config {
            query: query.clone(),
            file_path: file_path.clone(),
            ignore_case,
            line_numbers,
        })
    }
}

pub fn run(config: &Config) -> Result<bool, MinigrepError> {
    eprintln!("Cerco '{}' in {}", config.query, config.file_path);

    let contents = fs::read_to_string(&config.file_path).map_err(|e| MinigrepError::Read {
        path: config.file_path.clone(),
        source: e,
    })?;

    let result = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    if result.is_empty() {
        return Ok(false);
    }

    for (n, line) in &result {
        if config.line_numbers {
            println!("{n}: {line}");
        } else {
            println!("{line}");
        }
    }

    Ok(!result.is_empty())
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(query))
        .map(|(i, line)| (i + 1, line))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    let query = query.to_lowercase();

    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| line.to_lowercase().contains(&query))
        .map(|(i, line)| (i + 1, line))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- Aiuti ----------

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    const TESTO: &str = "\
Rust è veloce.
mi piace rust.
La pizza è buona.";

    // ---------- Ricerca ----------

    #[test]
    fn distingue_maiuscole() {
        assert_eq!(vec![(2, "mi piace rust.")], search("rust", TESTO));
    }

    #[test]
    fn ignora_maiuscole() {
        assert_eq!(
            vec![(1, "Rust è veloce."), (2, "mi piace rust.")],
            search_case_insensitive("rUsT", TESTO)
        );
    }

    #[test]
    fn numero_di_riga_corretto() {
        // "pizza" è alla riga 3: il numero deve essere quello del file,
        // non "primo risultato trovato"
        assert_eq!(vec![(3, "La pizza è buona.")], search("pizza", TESTO));
    }

    #[test]
    fn nessun_risultato() {
        assert!(search("banana", TESTO).is_empty());
    }

    // ---------- Config::build ----------

    #[test]
    fn config_senza_opzioni() {
        let config = Config::build(&args(&["minigrep", "ciao", "f.txt"])).unwrap();

        assert_eq!(config.query, "ciao");
        assert_eq!(config.file_path, "f.txt");
        assert!(!config.ignore_case);
        assert!(!config.line_numbers);
    }

    #[test]
    fn config_con_entrambe_le_opzioni_in_ordine_inverso() {
        let config = Config::build(&args(&["minigrep", "-n", "-i", "ciao", "f.txt"])).unwrap();

        assert_eq!(config.query, "ciao");
        assert_eq!(config.file_path, "f.txt");
        assert!(config.ignore_case);
        assert!(config.line_numbers);
    }

    #[test]
    fn config_opzione_sconosciuta() {
        let risultato = Config::build(&args(&["minigrep", "-x", "ciao", "f.txt"]));

        assert!(risultato.is_err());
    }
}
