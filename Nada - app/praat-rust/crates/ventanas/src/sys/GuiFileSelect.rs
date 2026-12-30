// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiFileSelect.cpp. Copyright (C) 2010-2026 Paul Boersma, 2013 Tom Naughton.
//! No están GetVersionEx (su resultado no se usa) ni setlocale (Rust no depende del idioma de C).
use crate::*;
use std::cell::Cell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{Foundation::HWND, System::Com::*, UI::Controls::Dialogs::*, UI::Shell::*};

/// autoMelderSaveCurrentFolder: los cuadros de Windows cambian la carpeta actual.
struct SaveFolder(Option<std::path::PathBuf>);
impl SaveFolder { fn nuevo() -> Self { Self(std::env::current_dir().ok()) } }
impl Drop for SaveFolder { fn drop(&mut self) { if let Some(d) = &self.0 { let _ = std::env::set_current_dir(d); } } }
fn duenna(parent: GuiWindow) -> HWND { if parent.si() && parent.d_xmShell.si() { parent.d_xmShell.window } else { null_mut() } }
/// Lo que devuelve GetOpenFileName: una ruta, o una carpeta y varios nombres.
pub(crate) fn separa_archivos(b: &[u16]) -> Vec<String> {
    let partes: Vec<String> = b.split(|x| *x == 0).take_while(|p| !p.is_empty()).map(String::from_utf16_lossy).collect();
    if partes.len() < 2 { return partes; }
    partes[1..].iter().map(|n| if partes[0].ends_with('\\') { format!("{}{n}", partes[0]) } else { format!("{}\\{n}", partes[0]) }).collect()
}
pub fn GuiFileSelect_getInfileNames(optionalParent: GuiWindow, title: &str, allowMultipleFiles: bool) -> Vec<String> {
    let _saveFolder = SaveFolder::nuevo();
    const MAXIMUM_SIZE: usize = 3_000_000;
    let mut fullFileName = vec![0u16; MAXIMUM_SIZE + 2];
    let (filtro, titulo) = ("All Files\0*.*\0\0".encode_utf16().collect::<Vec<_>>(), w(title));
    unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed(); // TODO: replace with Common Item Dialog API (since Vista)
        o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = duenna(optionalParent);
        o.lpstrFilter = filtro.as_ptr();
        o.lpstrFile = fullFileName.as_mut_ptr();
        o.nMaxFile = MAXIMUM_SIZE as u32;
        o.lpstrTitle = titulo.as_ptr();
        o.Flags = OFN_EXPLORER | OFN_LONGNAMES | OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | if allowMultipleFiles { OFN_ALLOWMULTISELECT } else { 0 };
        if GetOpenFileNameW(&mut o) != 0 { separa_archivos(&fullFileName) } else { vec![] }
    }
}
pub fn GuiFileSelect_getOutfileName(optionalParent: GuiWindow, title: &str, defaultName: &str) -> Option<String> {
    let _saveFolder = SaveFolder::nuevo();
    let mut fullFileName = [0u16; 302];
    let nombre = w(defaultName);
    let n = nombre.len().min(301);
    fullFileName[..n].copy_from_slice(&nombre[..n]);
    fullFileName[301] = 0;
    // En C++ el filtro propio es estático: Windows recuerda en él el último.
    thread_local!(static FILTRO: Cell<[u16; 102]> = const { Cell::new([0; 102]) });
    let mut filtro = FILTRO.get();
    let titulo = w(title);
    let bien = unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed();
        o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = duenna(optionalParent);
        o.lpstrCustomFilter = filtro.as_mut_ptr();
        o.nMaxCustFilter = 100;
        o.lpstrFile = fullFileName.as_mut_ptr();
        o.nMaxFile = 300;
        o.lpstrTitle = titulo.as_ptr();
        o.Flags = OFN_LONGNAMES | OFN_OVERWRITEPROMPT | OFN_EXPLORER | OFN_HIDEREADONLY;
        GetSaveFileNameW(&mut o) != 0
    };
    FILTRO.set(filtro);
    bien.then(|| de_w(&fullFileName))
}
/// Si se cancela, C++ devuelve la carpeta de la vez anterior (el búfer es estático), o un texto vacío la primera vez.
pub fn GuiFileSelect_getFolderName(optionalParent: GuiWindow, title: &str) -> String {
    let _saveFolder = SaveFolder::nuevo();
    thread_local! {
        static COM: Cell<bool> = const { Cell::new(false) };
        static CARPETA: std::cell::RefCell<Vec<u16>> = std::cell::RefCell::new(vec![0; 3002]);
    }
    let titulo = w(title);
    unsafe {
        if !COM.replace(true) { CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32); }
        let mut info: BROWSEINFOW = std::mem::zeroed();
        info.hwndOwner = duenna(optionalParent);
        info.ulFlags = BIF_EDITBOX | BIF_NEWDIALOGSTYLE; // BIF_USENEWUI
        info.lpszTitle = titulo.as_ptr();
        let idList = SHBrowseForFolderW(&info);
        let r = CARPETA.with(|c| { let mut c = c.borrow_mut(); SHGetPathFromIDListW(idList, c.as_mut_ptr()); de_w(&c) });
        CoTaskMemFree(idList.cast());
        r
    }
}
