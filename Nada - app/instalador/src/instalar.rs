#![windows_subsystem = "windows"]
//! Instala Nāda para la persona que lo abre, sin permisos de administrador.   Sin preguntas: Nada-Instalador.exe --callado [--en carpeta]
mod comun; use comun::*;
include!(concat!(env!("OUT_DIR"), "/archivos.rs"));
use rfd::{MessageButtons as B, MessageDialog, MessageDialogResult as R, MessageLevel as L};
use std::{io::Read, path::{Path, PathBuf}};
use windows::{core::{Interface, HSTRING}, Win32::{System::Com::*, UI::Shell::{IShellLinkW, ShellLink}}};

fn acceso(lnk: &Path, exe: &Path) -> windows::core::Result<()> { unsafe {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let s: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?; s.SetPath(&HSTRING::from(exe))?; s.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap()))?; s.SetDescription(&HSTRING::from("Ver, medir y tocar la melodía de una grabación"))?;
    s.cast::<IPersistFile>()?.Save(&HSTRING::from(lnk), true) } }

fn instala(d: &Path) -> Result<(), String> {
    std::fs::create_dir_all(d).map_err(|e| format!("No se puede escribir en {}.\n\n{e}", d.display()))?;
    // primero se escribe todo al lado y solo al final se cambia: si algo falla, la versión anterior sigue entera
    let mut n = 0u64; for (k, z) in ARCHIVOS { let mut b = vec![]; flate2::read::DeflateDecoder::new(*z).read_to_end(&mut b).map_err(|e| format!("El instalador está dañado: {e}"))?; n += b.len() as u64; std::fs::write(d.join(format!("{k}.nuevo")), &b).map_err(|e| format!("No se pudo copiar {k}. ¿Hay espacio en el disco?\n\n{e}"))?; }
    let mut orden: Vec<_> = ARCHIVOS.iter().collect(); orden.sort_by_key(|f| (f.0 != "nada.exe", !f.0.ends_with(".dll"))); // si la app está abierta falla el primero y no se cambia nada
    for (k, _) in orden { if let Err(e) = std::fs::rename(d.join(format!("{k}.nuevo")), d.join(k)) { for (k, _) in ARCHIVOS { let _ = std::fs::remove_file(d.join(format!("{k}.nuevo"))); } return Err(format!("No se pudo cambiar {k}. Si Nāda está abierta, ciérrala y vuelve a instalar.\n\n{e}")) } }
    let _ = std::fs::remove_file(d.join("error.txt")); let _ = std::fs::remove_file(d.join("Praat.exe")); /* lo llevaban las versiones anteriores */ let exe = d.join("nada.exe"); for l in accesos() { acceso(&l, &exe).map_err(|e| format!("No se pudo crear el acceso directo.\n\n{e}"))?; }
    let r = || -> windows_registry::Result<()> { let c = windows_registry::CURRENT_USER.create(CLAVE)?; let e = exe.display().to_string();
        for (k, v) in [("DisplayName", "Nāda".to_string()), ("DisplayVersion", "1.0.0".into()), ("DisplayIcon", e.clone()), ("InstallLocation", d.display().to_string()), ("UninstallString", format!("\"{}\"", d.join("Desinstalar.exe").display()))] { c.set_string(k, &v)?; } for (k, v) in [("EstimatedSize", (n / 1024) as u32), ("NoModify", 1), ("NoRepair", 1)] { c.set_u32(k, v)?; }
        let a = windows_registry::CURRENT_USER.create(CON)?; a.set_string("FriendlyAppName", "Nāda")?; a.create(r"shell\open\command")?.set_string("", format!("\"{e}\" \"%1\""))?; let t = a.create("SupportedTypes")?; for x in [".mp3", ".wav", ".flac", ".ogg", ".m4a"] { t.set_string(x, "")?; } Ok(()) };
    r().map_err(|e| format!("Nāda está copiada, pero no se pudo anotar en Windows.\n\n{e}"))
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let en = a.iter().position(|x| x == "--en").and_then(|i| a.get(i + 1)).map(PathBuf::from);
    let previa = windows_registry::CURRENT_USER.open(CLAVE).and_then(|k| k.get_string("InstallLocation")).ok().map(PathBuf::from); let mut d = en.or(previa).unwrap_or_else(|| var("LOCALAPPDATA").join("Programs").join("Nada"));
    if a.iter().any(|x| x == "--callado") { let r = instala(&d); if let Err(e) = &r { let _ = std::fs::write(d.join("error.txt"), e); } std::process::exit(r.is_err() as i32) }
    let (si, otra, no) = ("Instalar", "Elegir carpeta", "Cancelar");
    loop { match MessageDialog::new().set_title("Instalar Nāda").set_description(format!("Nāda se instalará en:\n{}\n\nOcupa unos 7 MB.", d.display())).set_buttons(B::YesNoCancelCustom(si.into(), otra.into(), no.into())).show() {
        R::Custom(s) if s == si => break, R::Yes => break,
        R::Custom(s) if s == otra => if let Some(p) = rfd::FileDialog::new().set_title("¿Dónde instalo Nāda?").pick_folder() { d = p.join("Nada") }, R::No => if let Some(p) = rfd::FileDialog::new().set_title("¿Dónde instalo Nāda?").pick_folder() { d = p.join("Nada") },
        _ => return } }
    match instala(&d) {
        Err(e) => { MessageDialog::new().set_level(L::Error).set_title("Instalar Nāda").set_description(e).show(); }
        Ok(()) => { let r = MessageDialog::new().set_title("Nāda está instalada").set_description("La tienes en el escritorio y en el menú Inicio.").set_buttons(B::OkCancelCustom("Abrir Nāda".into(), "Cerrar".into())).show(); if matches!(&r, R::Ok) || matches!(&r, R::Custom(s) if s == "Abrir Nāda") { let _ = std::process::Command::new(d.join("nada.exe")).current_dir(&d).spawn(); } }
    }
}
