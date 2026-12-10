# minigrep

Un piccolo `grep` scritto in Rust: cerca una parola dentro un file, o in tutti i file di una cartella, e
stampa le righe che la contengono.

È sia un **binario da riga di comando**, usabile al posto di `grep` per le ricerche semplici, sia una
**libreria** con funzioni di ricerca riutilizzabili in altri progetti Rust.

## Caratteristiche

- Ricerca di una sottostringa riga per riga
- Su una cartella cerca in tutti i file, sottocartelle comprese (con [`walkdir`](https://crates.io/crates/walkdir))
- `-i` ricerca senza distinguere maiuscole e minuscole
- `-n` mostra il numero di riga di ogni risultato
- Argomenti gestiti con [`clap`](https://crates.io/crates/clap): opzioni lunghe, brevi attaccate (`-in`),
  in qualsiasi posizione, `--help` e `--version`
- Codici di uscita compatibili con `grep`, quindi funziona negli script e nelle pipe
- I messaggi informativi vanno su `stderr`: su `stdout` finiscono solo i risultati
- Errori tipizzati con [`thiserror`](https://crates.io/crates/thiserror)

## Installazione

Serve Rust 1.85 o successivo (edition 2024).

```bash
git clone https://github.com/stebaia/minigrep.git
cd minigrep
cargo install --path .
```

Oppure, senza installare:

```bash
cargo run -- <parola> <file-o-cartella>
```

## Uso

```
minigrep [OPTIONS] <QUERY> <FILE_PATH>
```

| Opzione | Significato |
| --- | --- |
| `-i`, `--ignore-case` | ignora maiuscole e minuscole |
| `-n`, `--line-numbers` | stampa il numero di riga davanti a ogni risultato |
| `-h`, `--help` | mostra l'aiuto |
| `-V`, `--version` | mostra la versione |

### Esempi

Il repository include `poesia.txt` per fare prove:

```bash
$ minigrep ciao poesia.txt
Cerco 'ciao' in poesia.txt
ciao a tutti
ciao ciao

$ minigrep -in ciao poesia.txt
Cerco 'ciao' in poesia.txt
1: Ciao mondo
3: ciao a tutti
5: ciao ciao
```

Su una cartella ogni risultato è preceduto dal percorso del file, come fa `grep -r`:

```bash
$ minigrep -n fn src
Cerco 'fn' in src
src/main.rs:36: fn main() -> ExitCode {
src/lib.rs:25: pub fn run(config: &Config) -> Result<bool, MinigrepError> {
...
```

I file che non sono testo UTF-8 (immagini, binari) vengono saltati con un avviso su `stderr`, senza
fermare la ricerca.

Per cercare una parola che inizia con `-`, mettila dopo `--`:

```bash
minigrep -- -verbose config.txt
```

Dato che la riga `Cerco ...` va su `stderr`, si può scartare o redirigere i risultati senza sporcarli:

```bash
minigrep -i rust appunti.txt 2>/dev/null > risultati.txt
```

### Codici di uscita

Come `grep`:

| Codice | Significato |
| --- | --- |
| `0` | almeno una riga trovata |
| `1` | nessuna riga trovata |
| `2` | errore: argomenti mancanti, opzione sconosciuta, file illeggibile |

Su una cartella, un file illeggibile non è un errore: viene saltato e il codice dipende dagli altri file.

```bash
if minigrep -i errore app.log 2>/dev/null; then
    echo "ci sono errori nel log"
fi
```

## Uso come libreria

Aggiungi la dipendenza al tuo `Cargo.toml`:

```toml
[dependencies]
minigrep = { git = "https://github.com/stebaia/minigrep" }
```

Le funzioni di ricerca restituiscono coppie `(numero_di_riga, riga)`, con il numero di riga che parte da 1:

```rust
use minigrep::{search, search_case_insensitive};

let testo = "Rust è veloce.\nmi piace rust.\nLa pizza è buona.";

assert_eq!(search("rust", testo), vec![(2, "mi piace rust.")]);

assert_eq!(
    search_case_insensitive("RUST", testo),
    vec![(1, "Rust è veloce."), (2, "mi piace rust.")]
);
```

Per riusare l'intero comportamento della CLI:

```rust
use minigrep::{Config, run};

let config = Config {
    query: "ciao".into(),
    file_path: "poesia.txt".into(),
    ignore_case: true,
    line_numbers: false,
};
let trovato = run(&config)?;   // true se almeno una riga corrisponde
```

`file_path` è un `PathBuf` e può essere un file o una cartella.

| Elemento | Descrizione |
| --- | --- |
| `search(query, contents)` | ricerca che distingue le maiuscole |
| `search_case_insensitive(query, contents)` | ricerca che ignora le maiuscole |
| `Config` | `query`, `file_path`, `ignore_case`, `line_numbers` |
| `run(&config)` | legge il file o la cartella, cerca e stampa; restituisce `Ok(true)` se ha trovato qualcosa |
| `MinigrepError` | `Read { path, source }`: il file indicato non si può leggere |

## Test

```bash
cargo test
```

Due livelli di test:

- **unitari** (`src/lib.rs`): la ricerca, con e senza maiuscole, i numeri di riga, nessun risultato
- **del parsing con `clap`** (`src/main.rs`): opzioni attaccate e opzione sconosciuta
- **della CLI** (`tests/cli.rs`): eseguono il binario vero su `poesia.txt` e su cartelle temporanee
  create apposta, e controllano `stdout`, `stderr` e codice di uscita, come farebbe uno script

Per lanciare solo quelli della CLI:

```bash
cargo test --test cli
```

## Limiti

- Cerca una sottostringa letterale, non un'espressione regolare
- Su una cartella entra anche in quelle nascoste e di build (`.git`, `target`): conviene indicare la
  sottocartella giusta
- L'ordine dei file in una cartella dipende dal filesystem, non è alfabetico
- Non legge da `stdin`
- Ogni file viene caricato tutto in memoria

## Ispirazione

Il progetto nasce dal capitolo 12 di [The Rust Programming Language](https://doc.rust-lang.org/book/ch12-00-an-io-project.html),
esteso con le opzioni `-i` e `-n`, errori tipizzati e codici di uscita in stile `grep`.
