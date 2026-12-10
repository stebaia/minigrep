use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;


pub struct Config {
    pub query: String,
    pub file_path: PathBuf,
    pub ignore_case: bool,
    pub line_numbers: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum MinigrepError {
    #[error("impossibile leggere {}: {source}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
}




pub fn run(config: &Config) -> Result<bool, MinigrepError> {
    eprintln!("Cerco '{}' in {}", config.query, config.file_path.display());

    // CASO 1: un solo file.
    // Se non si riesce a leggere è un errore vero → codice 2, come prima.
    if !config.file_path.is_dir() {
        let contents = fs::read_to_string(&config.file_path).map_err(|e| MinigrepError::Read {
            path: config.file_path.clone(),
            source: e,
        })?;
        let found = search_and_print(config, &config.file_path, &contents, false);
        return Ok(found);
    }

    // CASO 2: una cartella.
    // Raccolgo tutti i file, anche nelle sottocartelle.
    let files: Vec<PathBuf> = WalkDir::new(&config.file_path)
        .into_iter()
        .filter_map(|voce| voce.ok())
        .filter(|voce| voce.file_type().is_file())
        .map(|voce| voce.into_path())
        .collect();

    let mut found_any = false;

    for path in &files {
        // Un file illeggibile (binario, permessi) non ferma tutto: avviso e vado avanti.
        let contents = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("avviso: salto {}: {e}", path.display());
                continue;
            }
        };

        if search_and_print(config, path, &contents, true) {
            found_any = true;
        }
    }

    Ok(found_any)
}

/// Cerca in un testo, stampa i risultati e dice se ha trovato qualcosa.
fn search_and_print(config: &Config, path: &Path, contents: &str, show_path: bool) -> bool {
    let results = if config.ignore_case {
        search_case_insensitive(&config.query, contents)
    } else {
        search(&config.query, contents)
    };

    for (n, line) in &results {
        match (show_path, config.line_numbers) {
            (true, true) => println!("{}:{n}: {line}", path.display()),
            (true, false) => println!("{}: {line}", path.display()),
            (false, true) => println!("{n}: {line}"),
            (false, false) => println!("{line}"),
        }
    }

    !results.is_empty()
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

    const TESTO: &str = "\
Rust è veloce.
mi piace rust.
La pizza è buona.";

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

    #[test]
    fn testo_vuoto() {
        assert!(search("rust", "").is_empty());
    }

    #[test]
    fn piu_occorrenze_nella_stessa_riga_contano_una_volta() {
        assert_eq!(vec![(1, "ciao ciao")], search("ciao", "ciao ciao"));
    }
}
