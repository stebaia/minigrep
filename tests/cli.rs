//! Test d'integrazione: eseguono il binario `minigrep` vero e controllano
//! stdout, stderr e codice di uscita, come farebbe uno script.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

// ---------- Aiuti ----------

fn poesia() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("poesia.txt")
        .to_string_lossy()
        .into_owned()
}

fn minigrep(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .args(args)
        .output()
        .expect("impossibile avviare minigrep")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Righe di stdout in ordine alfabetico: l'ordine in cui `walkdir` visita
/// i file dipende dal filesystem, quindi i test sulle cartelle non ci contano.
fn righe_ordinate(out: &Output) -> Vec<String> {
    let mut righe: Vec<String> = stdout(out).lines().map(String::from).collect();
    righe.sort();
    righe
}

/// Cartella temporanea con un nome unico per test, cancellata alla fine.
struct Cartella(PathBuf);

impl Cartella {
    fn nuova(nome: &str) -> Cartella {
        let path = std::env::temp_dir().join(format!("minigrep-{}-{nome}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Cartella(path)
    }

    fn file(&self, relativo: &str, contenuto: &[u8]) -> PathBuf {
        let path = self.0.join(relativo);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contenuto).unwrap();
        path
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn arg(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Cartella {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// ---------- Ricerca ----------

#[test]
fn trova_le_righe_distinguendo_le_maiuscole() {
    let out = minigrep(&["ciao", &poesia()]);

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "ciao a tutti\nciao ciao\n");
}

#[test]
fn con_i_ignora_le_maiuscole() {
    let out = minigrep(&["-i", "ciao", &poesia()]);

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "Ciao mondo\nciao a tutti\nciao ciao\n");
}

#[test]
fn con_n_stampa_i_numeri_di_riga() {
    let out = minigrep(&["-n", "ciao", &poesia()]);

    assert_eq!(stdout(&out), "3: ciao a tutti\n5: ciao ciao\n");
}

#[test]
fn opzioni_combinate_in_qualsiasi_posizione() {
    let attesa = "1: Ciao mondo\n3: ciao a tutti\n5: ciao ciao\n";

    for args in [
        ["-i", "-n", "ciao", &poesia()],
        ["-n", "-i", "ciao", &poesia()],
        ["ciao", &poesia(), "-i", "-n"],
        ["--ignore-case", "--line-numbers", "ciao", &poesia()],
    ] {
        let out = minigrep(&args);
        assert_eq!(stdout(&out), attesa, "argomenti: {args:?}");
    }
}

#[test]
fn opzioni_brevi_attaccate() {
    let out = minigrep(&["-in", "ciao", &poesia()]);

    assert_eq!(stdout(&out), "1: Ciao mondo\n3: ciao a tutti\n5: ciao ciao\n");
}

#[test]
fn dopo_il_doppio_trattino_cerca_parole_che_iniziano_con_trattino() {
    // "-x" non è un'opzione ma la parola da cercare: non c'è in poesia.txt,
    // quindi esce con 1 (nessun risultato), non con 2 (errore)
    let out = minigrep(&["--", "-x", &poesia()]);

    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("Cerco '-x'"));
}

// ---------- Aiuto e versione ----------

#[test]
fn help_esce_con_0_e_descrive_le_opzioni() {
    let out = minigrep(&["--help"]);

    assert_eq!(out.status.code(), Some(0));
    let aiuto = stdout(&out);
    assert!(aiuto.contains("--ignore-case"));
    assert!(aiuto.contains("--line-numbers"));
}

#[test]
fn version_stampa_la_versione_del_crate() {
    let out = minigrep(&["--version"]);

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out).trim(), format!("minigrep {}", env!("CARGO_PKG_VERSION")));
}

// ---------- Codici di uscita ----------

#[test]
fn nessun_risultato_esce_con_1_e_stdout_vuoto() {
    let out = minigrep(&["banana", &poesia()]);

    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
}

#[test]
fn senza_argomenti_esce_con_2_e_mostra_l_uso() {
    let out = minigrep(&[]);

    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("Usage: minigrep"));
    assert!(stdout(&out).is_empty());
}

#[test]
fn un_solo_argomento_esce_con_2() {
    let out = minigrep(&["ciao"]);

    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn opzione_sconosciuta_esce_con_2() {
    let out = minigrep(&["-x", "ciao", &poesia()]);

    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("unexpected argument '-x'"));
}

#[test]
fn file_inesistente_esce_con_2() {
    let out = minigrep(&["ciao", "file_che_non_esiste.txt"]);

    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("impossibile leggere file_che_non_esiste.txt"));
    assert!(stdout(&out).is_empty());
}

// ---------- Ricerca in una cartella ----------

#[test]
fn in_una_cartella_cerca_anche_nelle_sottocartelle() {
    let dir = Cartella::nuova("sottocartelle");
    let a = dir.file("a.txt", b"ciao a\nniente\n");
    let b = dir.file("sotto/b.txt", b"zero\nciao b\n");
    dir.file("sotto/profonda/c.txt", b"nessuna corrispondenza\n");

    let out = minigrep(&["ciao", dir.arg()]);

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        righe_ordinate(&out),
        vec![
            format!("{}: ciao a", a.display()),
            format!("{}: ciao b", b.display()),
        ]
    );
}

#[test]
fn in_una_cartella_con_n_stampa_percorso_e_numero_di_riga() {
    let dir = Cartella::nuova("numeri");
    let b = dir.file("b.txt", b"zero\nuno\nCiao b\n");

    let out = minigrep(&["-in", "ciao", dir.arg()]);

    assert_eq!(stdout(&out), format!("{}:3: Ciao b\n", b.display()));
}

#[test]
fn un_file_non_utf8_viene_saltato_con_un_avviso() {
    let dir = Cartella::nuova("binario");
    let testo = dir.file("testo.txt", b"ciao\n");
    let binario = dir.file("immagine.bin", b"\xff\xfe ciao");

    let out = minigrep(&["ciao", dir.arg()]);

    // il file binario non ferma la ricerca e non è un errore
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), format!("{}: ciao\n", testo.display()));
    assert!(stderr(&out).contains(&format!("avviso: salto {}", binario.display())));
}

#[test]
fn cartella_senza_corrispondenze_esce_con_1() {
    let dir = Cartella::nuova("senza");
    dir.file("a.txt", b"niente qui\n");

    let out = minigrep(&["banana", dir.arg()]);

    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
}

#[test]
fn cartella_vuota_esce_con_1() {
    let dir = Cartella::nuova("vuota");

    let out = minigrep(&["ciao", dir.arg()]);

    assert_eq!(out.status.code(), Some(1));
    assert!(dir.path().is_dir());
}

#[test]
fn su_un_solo_file_non_stampa_il_percorso() {
    let dir = Cartella::nuova("singolo");
    let file = dir.file("a.txt", b"ciao\n");

    let out = minigrep(&["ciao", file.to_str().unwrap()]);

    assert_eq!(stdout(&out), "ciao\n");
}

// ---------- stdout pulito ----------

#[test]
fn il_messaggio_informativo_va_solo_su_stderr() {
    let out = minigrep(&["ciao", &poesia()]);

    assert!(stderr(&out).contains("Cerco 'ciao'"));
    assert!(!stdout(&out).contains("Cerco"));
}
