// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Preferences.cpp, sys/praat.cpp, melder/melder_audio.cpp, fon/LongSound.cpp,
//! foned/SoundRecorder.cpp y sys/Editor.cpp. Copyright (C) Paul Boersma, David Weenink.
//! Por ahora sólo una carpeta explícita de la aplicación de desarrollo en Windows.
use crate::{ajustes_audio, pon_salida, SoundRecorder_getBufferSizePref_MB, SoundRecorder_setBufferSizePref_MB};
use praat_graficos::Font;
use praat_melder::ftoa::{atof, atoi, double};
use praat_ordenes::estadisticas::{self, Statistics};
use praat_ordenes::fon::{LongSound_getBufferSizePref_seconds, LongSound_setBufferSizePref_seconds};
use std::{cell::RefCell, collections::BTreeMap, fs, io::{self, Write}, path::{Path, PathBuf}, rc::Rc};
use praat_ventanas::{AJUSTES_POSTSCRIPT, cjkFontStyle, pon_cjkFontStyle, praat_picture_estado,
    praat_picture_mouse_selects_inner_viewport, praat_picture_restaura_preferencias};

thread_local! {
    static CARPETA: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static ARCHIVOS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BOTONES: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

const NIVELES: [&str; 4] = ["synchronous (nothing)", "calling back (view running cursor)",
    "interruptable (Escape key stops playing)", "asynchronous (anything)"];

const CJK: [&str; 2] = ["Chinese", "Japanese"];
const GRISES: [&str; 2] = ["finest", "photocopyable"];
const FUENTES: [&str; 4] = ["automatic", "Linotype", "Monotype", "PS Monotype"];

fn aplica(clave: &str, valor: &str) {
    let mut s = ajustes_audio::salida();
    let mut ps = AJUSTES_POSTSCRIPT.get();
    match clave {
        "TextEncoding.inputEncoding" => {
            if let Some(modo) = praat_melder::readtext::InputEncoding::from_text(valor) {
                praat_melder::readtext::Melder_setInputEncoding(modo);
            }
        }
        "TextEncoding.outputEncoding.2" => {
            let _ = praat_ordenes::guarda::fija_codificacion_texto(valor);
        }
        "Graphics.cjkFontStyle" => if let Some(i) = CJK.iter().position(|&v| v == valor) { pon_cjkFontStyle(i as i32) },
        "Printer.spots" => if let Some(i) = GRISES.iter().position(|&v| v == valor) { ps.1 = i as i32 },
        "Printer.fontChoiceStrategy" => if let Some(i) = FUENTES.iter().position(|&v| v == valor) { ps.2 = i as i32 },
        "Printer.allowDirectPostScript" => ps.0 = valor.starts_with("yes") || valor.parse::<i64>().is_ok_and(|n| n != 0),
        "Audio.maximumAsynchronicity" => {
            if let Some(n) = NIVELES.iter().position(|&v| v == valor) { s.maximo = n as i64 }
        }
        "Audio.silenceBefore2" | "Audio.silenceAfter2" => {
            if let Some(x) = valor.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0) {
                if clave == "Audio.silenceBefore2" { s.antes = x } else { s.despues = x }
            }
        }
        "LongSound.bufferLength2" => if let Ok(n) = valor.parse() { LongSound_setBufferSizePref_seconds(n) },
        "SoundRecorder.bufferSizeInMegabytes" => if let Ok(n) = valor.parse() { SoundRecorder_setBufferSizePref_MB(n) },
        _ => return,
    }
    AJUSTES_POSTSCRIPT.set(ps);
    ajustes_audio::restaura(s);
}

fn valores() -> BTreeMap<&'static str, String> {
    let s = ajustes_audio::salida();
    let (directo, gris, fuente) = AJUSTES_POSTSCRIPT.get();
    let picture = praat_picture_estado();
    BTreeMap::from([
        ("Graphics.cjkFontStyle", CJK[cjkFontStyle() as usize].to_owned()),
        ("Printer.spots", GRISES[gris as usize].to_owned()),
        ("TextEncoding.inputEncoding", praat_melder::readtext::Melder_getInputEncoding().text().to_owned()),
        ("TextEncoding.outputEncoding.2", praat_ordenes::guarda::codificacion_texto().to_owned()),
        ("Printer.fontChoiceStrategy", FUENTES[fuente as usize].to_owned()),
        ("Printer.allowDirectPostScript", if directo { "yes" } else { "no" }.into()),
        ("Audio.maximumAsynchronicity", NIVELES[s.maximo as usize].to_owned()),
        ("Audio.silenceBefore2", double(s.antes)),
        ("Audio.silenceAfter2", double(s.despues)),
        ("LongSound.bufferLength2", LongSound_getBufferSizePref_seconds().to_string()),
        ("SoundRecorder.bufferSizeInMegabytes", SoundRecorder_getBufferSizePref_MB().to_string()),
        ("Picture.font", picture.font),
        ("Picture.fontSize", double(picture.fontSize)),
        ("Picture.mouseSelectsInnerViewport", if praat_picture_mouse_selects_inner_viewport() { "yes" } else { "no" }.into()),
    ])
}

fn lee(ruta: &Path) -> io::Result<String> {
    let bytes = match fs::read(ruta) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Err(e),
    };
    let error = || io::Error::new(io::ErrorKind::InvalidData, "Preferences.txt: codificación no válida");
    if bytes.starts_with(&[0xfe, 0xff]) || bytes.starts_with(&[0xff, 0xfe]) {
        if bytes.len() % 2 != 0 { return Err(error()); }
        let unidades: Vec<_> = bytes[2..].chunks_exact(2).map(|b| {
            if bytes[0] == 0xfe { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) }
        }).collect();
        return String::from_utf16(&unidades).map_err(|_| error());
    }
    String::from_utf8(bytes).map_err(|_| error())
}

// Sólo se sustituyen claves implementadas. Se conservan las demás y se escribe
// primero en el mismo directorio para no truncar el archivo en caso de error.
fn escribe(ruta: &Path, datos: &[u8]) -> io::Result<()> {
    let tmp = ruta.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let r = f.write_all(datos).and_then(|_| f.sync_all());
    drop(f);
    let r = r.and_then(|_| fs::rename(&tmp, ruta));
    if r.is_err() { let _ = fs::remove_file(tmp); }
    r
}

fn guarda(ruta: &Path) -> io::Result<()> {
    let texto = lee(ruta)?;
    let mut entradas = BTreeMap::new();
    for linea in texto.lines() {
        let Some((k, v)) = linea.split_once(": ") else {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Preferences.txt: línea desconocida"));
        };
        if entradas.insert(k, v.to_string()).is_some() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Preferences.txt: clave repetida"));
        }
    }
    entradas.extend(valores());
    if let Some(stats) = estadisticas::statistics() {
        entradas.insert("PraatShell.batchSessions", stats.batchSessions.to_string());
        entradas.insert("PraatShell.interactiveSessions", stats.interactiveSessions.to_string());
        entradas.insert("PraatShell.memory", double(stats.memory));
        entradas.insert("PraatShell.dateOfFirstSession", stats.dateOfFirstSession);
    }
    let out: String = entradas.into_iter().map(|(k,v)| format!("{k}: {v}\r\n")).collect();
    guarda_texto(ruta, &out)
}

fn guarda_texto(ruta: &Path, out: &str) -> io::Result<()> {
    if out.is_ascii() { return escribe(ruta, out.as_bytes()); }
    let bytes: Vec<_> = std::iter::once(0xfeff).chain(out.encode_utf16()).flat_map(u16::to_be_bytes).collect();
    escribe(ruta, &bytes)
}

pub fn instala(args: &[String]) -> io::Result<()> {
    let mut stats = Statistics::default();
    let resultado = carga(args, &mut stats);
    estadisticas::praat_statistics_prefsChanged(stats, false);
    resultado
}

fn carga(args: &[String], stats: &mut Statistics) -> io::Result<()> {
    let Some(dir) = args.iter().filter_map(|a| a.strip_prefix("--pref-dir=")).last() else { return Ok(()) };
    let dir = fs::canonicalize(dir)?;
    if !dir.is_dir() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Se esperaba una carpeta")); }
    CARPETA.with(|c| *c.borrow_mut() = Some(dir.clone()));
    if args.iter().any(|a| a == "--no-pref-files") { return Ok(()); }
    let ruta = dir.join("Preferences.txt");
    let (mut font, mut size, mut interior) = (Font::Times, 10.0, false);
    for linea in lee(&ruta)?.lines() {
        let Some((k, v)) = linea.split_once(": ") else { break };
        match k {
            "PraatShell.batchSessions" => stats.batchSessions = atoi(v),
            "PraatShell.interactiveSessions" => stats.interactiveSessions = atoi(v),
            "PraatShell.memory" => stats.memory = atof(v),
            "PraatShell.dateOfFirstSession" => stats.dateOfFirstSession = v.to_owned(),
            "Picture.font" => font = match v {
                "Helvetica" | "helvetica" => Font::Helvetica,
                "Courier" | "courier" => Font::Courier,
                "Palatino" | "palatino" => Font::Palatino,
                _ => Font::Times,
            },
            "Picture.fontSize" => size = atof(v),
            "Picture.mouseSelectsInnerViewport" => interior = v.starts_with("yes") || (!v.starts_with("no") && atoi(v) != 0),
            _ => aplica(k, v),
        }
    }
    praat_picture_restaura_preferencias(font, size, interior);
    ARCHIVOS.set(true);
    pon_salida(Some(Rc::new(move |codigo| {
        if codigo == 0 {
            estadisticas::praat_statistics_exit();
            if let Err(e) = guarda(&ruta) { eprintln!("Preferences.txt: {e}"); }
            if let Err(e) = guarda_botones(&dir.join("Buttons.txt")) { eprintln!("Buttons.txt: {e}"); }
        }
        std::process::exit(codigo);
    })));
    Ok(())
}

/// sys/praat.cpp y sys/praat_menuCommands.cpp. Sólo se interpretan las seis
/// declaraciones que genera praat_botones. No se ejecutan guiones al leerlas.
fn campo<'a>(s: &mut &'a str) -> Option<&'a str> {
    let texto = s.trim_start();
    if let Some(resto) = texto.strip_prefix('"') {
        let (v, cola) = resto.split_once('"')?;
        if !cola.is_empty() && !cola.starts_with(' ') { return None; }
        *s = cola.trim_start();
        Some(v)
    } else {
        let (v, cola) = texto.split_once(' ').unwrap_or((texto, ""));
        *s = cola.trim_start();
        (!v.is_empty()).then_some(v)
    }
}

fn boton(linea: &str) -> Option<()> {
    use praat_ventanas::*;
    let (tipo, mut s) = linea.split_once("... ")?;
    match tipo {
        "Add menu command" => {
            let (w, m, t, a) = (campo(&mut s)?, campo(&mut s)?, campo(&mut s)?, campo(&mut s)?);
            let nivel = campo(&mut s)?.parse().ok()?;
            praat_addMenuCommandScript(w, m, t, a, nivel, s).ok()?;
        }
        "Hide menu command" | "Show menu command" => {
            let (w, m) = (campo(&mut s)?, campo(&mut s)?);
            if tipo.starts_with("Hide") { praat_hideMenuCommand(w, m, s) }
            else { praat_showMenuCommand(w, m, s) }
        }
        "Add action command" => {
            let mut clases = [""; 3];
            let mut n = [0; 3];
            for i in 0..3 {
                clases[i] = campo(&mut s)?;
                n[i] = campo(&mut s)?.parse().ok()?;
            }
            let (t, a) = (campo(&mut s)?, campo(&mut s)?);
            let nivel = campo(&mut s)?.parse().ok()?;
            praat_addActionScript(clases, n, t, a, nivel, s).ok()?;
        }
        "Hide action command" | "Show action command" => {
            let clases = [campo(&mut s)?, campo(&mut s)?, campo(&mut s)?];
            if tipo.starts_with("Hide") { praat_hideAction_classNames(clases, s).ok()? }
            else { praat_showAction_classNames(clases, s).ok()? }
        }
        _ => return None,
    }
    Some(())
}

pub fn lee_botones() {
    if !ARCHIVOS.get() { return; }
    let Some(dir) = CARPETA.with(|c| c.borrow().clone()) else { return; };
    let Ok(texto) = lee(&dir.join("Buttons.txt")) else { return; };
    let mut completo = true;
    for linea in texto.lines() {
        if linea.is_empty() || linea.starts_with('#') { continue; }
        if boton(linea).is_none() { completo = false; }
    }
    if completo { BOTONES.with(|b| *b.borrow_mut() = Some((texto, crate::praat_botones()))); }
}

fn guarda_botones(ruta: &Path) -> io::Result<()> {
    let Some((original, inicio)) = BOTONES.with(|b| b.borrow_mut().take()) else { return Ok(()); };
    let nuevo = crate::praat_botones();
    if inicio != nuevo && lee(ruta)? == original { guarda_texto(ruta, &nuevo.replace('\n', "\r\n"))?; }
    Ok(())
}

pub(crate) fn devuelve(objeto: &dyn praat_objetos::thing::Data) -> crate::R<()> {
    let Some(dir) = CARPETA.with(|c| c.borrow().clone()) else {
        return crate::throw("Send back to calling program requires --pref-dir.");
    };
    let ruta = dir.join("praat_backToCaller.Data");
    use praat_ordenes::guarda::{Data_guarda, Forma};
    let datos = Data_guarda(objeto, &ruta.to_string_lossy(), Forma::Texto)?;
    if let Err(e) = escribe(&ruta, &datos) { return crate::throw(format!("Cannot return data: {e}")); }
    Ok(())
}
