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
    ] {
        let out = minigrep(&args);
        assert_eq!(stdout(&out), attesa, "argomenti: {args:?}");
    }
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
    assert!(stderr(&out).contains("uso: minigrep"));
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
    assert!(stderr(&out).contains("opzione sconosciuta: -x"));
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
