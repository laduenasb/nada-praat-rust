#![windows_subsystem = "windows"]
//! Quita Nāda. Un programa no puede borrarse a sí mismo: se copia a la carpeta temporal y sigue desde allí.
mod comun; use comun::*;
use rfd::{MessageButtons as B, MessageDialog, MessageDialogResult as R, MessageLevel as L};
const MIOS: &[&str] = &["nada.exe", "WebView2Loader.dll", "Praat.exe", "Licencias.txt", "Desinstalar.exe", "error.txt"];
fn main() {
    let a: Vec<String> = std::env::args().collect(); let callado = a.iter().any(|x| x == "--callado"); let yo = std::env::current_exe().unwrap();
    let Some(i) = a.iter().position(|x| x == "--borra") else {
        if !callado { let r = MessageDialog::new().set_title("Quitar Nāda").set_description("Se quitará el programa. Tus grabaciones no se tocan, y tus notas y correcciones se conservan por si vuelves a instalarla.").set_buttons(B::OkCancelCustom("Quitar".into(), "Cancelar".into())).show(); if !(matches!(&r, R::Ok) || matches!(&r, R::Custom(s) if s == "Quitar")) { return } }
        let t = std::env::temp_dir().join("Nada-desinstalar.exe"); let dir = yo.parent().unwrap(); let mut c = std::process::Command::new(&t); c.arg("--borra").arg(dir).current_dir(std::env::temp_dir()); if callado { c.arg("--callado"); } if std::fs::copy(&yo, &t).is_ok() { let _ = c.spawn(); } return };
    let d = std::path::PathBuf::from(&a[i + 1]); if !d.join("nada.exe").is_file() || !d.join("Desinstalar.exe").is_file() { return } // solo una carpeta que sea de Nāda
    let mut falta = vec![]; for i in 0..20 { std::thread::sleep(std::time::Duration::from_millis(250)); let p = d.join(MIOS[0]); if p.exists() && std::fs::remove_file(&p).is_err() { falta = vec![&MIOS[0]]; if i >= 7 { break } continue } // abierta: no se toca nada más
        falta = MIOS.iter().filter(|f| { let p = d.join(f); p.exists() && std::fs::remove_file(&p).is_err() }).collect(); if falta.is_empty() { break } }
    if falta.is_empty() { let _ = std::fs::remove_dir(&d); for l in accesos() { let _ = std::fs::remove_file(l); } let _ = windows_registry::CURRENT_USER.remove_tree(CLAVE); let _ = windows_registry::CURRENT_USER.remove_tree(CON); }
    if !callado { let m = MessageDialog::new().set_title("Quitar Nāda"); if falta.is_empty() { m.set_description("Nāda ya no está en este equipo.").show(); } else { m.set_level(L::Error).set_description("Nāda está abierta. Ciérrala y vuelve a quitarla.").show(); } }
}
