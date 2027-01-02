// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_files.cpp (Paul Boersma): nombres de archivo y carpeta con las reglas de Windows.
//! Aquí una ruta es texto, como `structMelderFile::path`; la carpeta nula (el escritorio) es "".
//! Los separadores se suponen ya convertidos a `\`, como hace `Melder_relativePathToFile`.
use std::sync::RwLock;

pub const kMelder_MAXPATH: usize = 1023;

/// Melder_sprint sobre una ruta: si no cabe, queda rellena de signos de interrogación.
fn sprint(trozos: &[&str]) -> String {
    let r = trozos.concat();
    if r.chars().count() > kMelder_MAXPATH { "?".repeat(kMelder_MAXPATH) } else { r }
}

pub fn MelderFile_name(path: &str) -> &str { path.rfind('\\').map_or(path, |i| &path[i + 1..]) }
pub fn MelderFolder_name(path: &str) -> &str { path.rfind('\\').map_or(path, |i| &path[i + 1..]) }

/// El escritorio es la cadena vacía.
fn Melder_getDesktop() -> String { String::new() }

/// La madre de `C:\AUTOEXEC.BAT` es `C:\`; la de `\\Swine\init.txt`, `\\Swine\`.
pub fn MelderFile_getParentFolder(file: &str) -> String {
    if let Some(colon) = file.find(':') {
        let Some(barra) = file.rfind('\\') else { return Melder_getDesktop() };
        if barra == colon + 1 { file[..=barra].into() } else { file[..barra].into() }
    } else if file.starts_with("\\\\") {
        let Some(barra) = file[2..].rfind('\\').map(|i| i + 2) else { return Melder_getDesktop() };
        let izquierda = file[2..].find('\\').map(|i| i + 2);
        if izquierda == Some(barra) { file[..=barra].into() } else { file[..barra].into() }
    } else {
        Melder_getDesktop()
    }
}

/// La madre de `C:\WINDOWS` es `C:\`; la de `E:\` y la de `\\Swine\`, el escritorio.
pub fn MelderFolder_getParentFolder(subfolder: &str) -> String {
    if let Some(colon) = subfolder.find(':') {
        let Some(barra) = subfolder.rfind('\\') else { return Melder_getDesktop() };   // LPT1:
        if barra + 1 == subfolder.len() { Melder_getDesktop() }
        else if barra == colon + 1 { subfolder[..=barra].into() }
        else { subfolder[..barra].into() }
    } else if subfolder.starts_with("\\\\") {
        let Some(barra) = subfolder[2..].rfind('\\').map(|i| i + 2) else { return Melder_getDesktop() };   // \\Swine
        if barra + 1 == subfolder.len() { return Melder_getDesktop() }
        let izquierda = subfolder[2..].find('\\').map(|i| i + 2);
        if izquierda == Some(barra) { subfolder[..=barra].into() } else { subfolder[..barra].into() }
    } else {
        Melder_getDesktop()
    }
}

pub fn MelderFolder_getSubfolder(parentFolder: &str, subfolderName: &str) -> String {
    if parentFolder.ends_with('\\') { sprint(&[parentFolder, subfolderName]) }
    else { sprint(&[parentFolder, "\\", subfolderName]) }
}

/// Melder_getHomeDir: USERPROFILE, o HOMEDRIVE y HOMEPATH.
pub fn Melder_getHomeDir() -> crate::R<String> {
    let variable = |n: &str| std::env::var_os(n).map(|x| x.to_string_lossy().into_owned()).filter(|x| !x.is_empty());
    if let Some(p) = variable("USERPROFILE") {
        if p.encode_utf16().count() > kMelder_MAXPATH { return crate::throw("Home folder name too long.") }
        return Ok(sprint(&[&p]));
    }
    if let Some(d) = variable("HOMEDRIVE") {
        if d.encode_utf16().count() > kMelder_MAXPATH { return crate::throw("Home drive name too long.") }
        return Ok(sprint(&[&d, &variable("HOMEPATH").unwrap_or_default()]));
    }
    Ok(String::new())
}

static thePreferencesFolder: RwLock<String> = RwLock::new(String::new());
pub fn Melder_setPreferencesFolder(path: &str) { *thePreferencesFolder.write().unwrap() = sprint(&[path]); }
pub fn Melder_preferencesFolder() -> String { thePreferencesFolder.read().unwrap().clone() }
/// La carpeta de Praat 5 y 6: `<casa>\Praat`.
pub fn Melder_preferencesFolder5() -> crate::R<String> {
    Ok(sprint(&[&Melder_getHomeDir()?, "\\", &crate::app::Melder_upperCaseAppName()]))
}
/// La de Praat 7: `<casa>\AppData\Roaming\Praat`.
pub fn Melder_preferencesFolder7() -> crate::R<String> {
    Ok(sprint(&[&Melder_getHomeDir()?, "\\AppData\\Roaming\\", &crate::app::Melder_upperCaseAppName()]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_y_madres() {
        assert_eq!(MelderFile_name("C:\\a\\b.txt"), "b.txt");
        assert_eq!(MelderFile_name("b.txt"), "b.txt");
        assert_eq!(MelderFolder_name("C:\\"), "");
        for (f, m) in [("C:\\WINDOWS\\CTRL.DLL", "C:\\WINDOWS"), ("E:\\Praat.exe", "E:\\"), ("\\\\Swine\\Apps\\init.txt", "\\\\Swine\\Apps"),
            ("\\\\Swine\\init.txt", "\\\\Swine\\"), ("\\\\init.txt", ""), ("C:x", ""), ("a\\b", "")] {
            assert_eq!(MelderFile_getParentFolder(f), m, "{f}");
        }
        for (f, m) in [("C:\\WINDOWS\\FONTS", "C:\\WINDOWS"), ("C:\\WINDOWS", "C:\\"), ("E:\\", ""), ("\\\\Swine\\Apps\\Praats", "\\\\Swine\\Apps"),
            ("\\\\Swine\\Apps", "\\\\Swine\\"), ("\\\\Swine\\", ""), ("\\\\Swine", ""), ("LPT1:", ""), ("a\\b", ""), ("", "")] {
            assert_eq!(MelderFolder_getParentFolder(f), m, "{f}");
        }
        assert_eq!(MelderFolder_getSubfolder("C:\\", "x"), "C:\\x");
        assert_eq!(MelderFolder_getSubfolder("\\\\Swine\\", "x"), "\\\\Swine\\x");
        assert_eq!(MelderFolder_getSubfolder("C:", "x"), "C:\\x");
        assert_eq!(MelderFolder_getSubfolder("C:\\a", &"b".repeat(2000)), "?".repeat(1023));
    }

    #[test]
    fn preferencias() {
        Melder_setPreferencesFolder("D:\\p");
        assert_eq!(Melder_preferencesFolder(), "D:\\p");
        assert!(Melder_preferencesFolder5().unwrap().ends_with("\\Praat"));
        assert!(Melder_preferencesFolder7().unwrap().ends_with("\\AppData\\Roaming\\Praat"));
    }
}
