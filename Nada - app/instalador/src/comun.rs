use std::path::PathBuf;
pub const CLAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Nada";
pub const CON: &str = r"Software\Classes\Applications\nada.exe";
#[allow(dead_code)]
pub fn var(k: &str) -> PathBuf { PathBuf::from(std::env::var_os(k).unwrap_or_default()) }
/// Accesos directos: menú Inicio y escritorio. NADA_ACCESOS los lleva a otra carpeta para las pruebas.
pub fn accesos() -> Vec<PathBuf> {
    if let Some(p) = std::env::var_os("NADA_ACCESOS") { return vec![PathBuf::from(p).join("Nāda.lnk")] }
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    [&FOLDERID_Programs, &FOLDERID_Desktop].into_iter().filter_map(|f| unsafe { let p = SHGetKnownFolderPath(f, KF_FLAG_DEFAULT, None).ok()?; let s = p.to_string().ok(); windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _)); s }).map(|s| PathBuf::from(s).join("Nāda.lnk")).collect()
}
