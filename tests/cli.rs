//! Test d'integrazione: eseguono il binario `minigrep` vero e controllano
//! stdout, stderr e codice di uscita, come farebbe uno script.

use std::path::PathBuf;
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

// ---------- stdout pulito ----------

#[test]
fn il_messaggio_informativo_va_solo_su_stderr() {
    let out = minigrep(&["ciao", &poesia()]);

    assert!(stderr(&out).contains("Cerco 'ciao'"));
    assert!(!stdout(&out).contains("Cerco"));
}
