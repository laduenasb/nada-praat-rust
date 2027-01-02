// SPDX-License-Identifier: GPL-3.0-or-later
//! El registro de órdenes de Praat (registro.txt, generado por generar/registro.py desde los praat_*.cpp).
use std::{collections::HashMap, sync::OnceLock};

/// Tipos de campo de sys/Ui.h (_kUiField_type). Las cabeceras y comentarios no llegan aquí.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tipo { Real, RealOrUndefined, Nonnegative, Positive, Integer, Natural0, Natural1, Word, Sentence, Colour, Channel, Text, Formula, Infile, Outfile, Folder,
    RealVector, PositiveVector, IntegerVector, Natural0Vector, Natural1Vector, RealMatrix, StringArray, Boolean, Choice, List }
pub struct Campo {
    pub etiqueta: String,
    pub tipo: Tipo, pub variable: String, pub nombre: String, pub omision: String,
    /// Opciones de CHOICE y OPTIONMENU.
    pub opciones: Vec<String>,
    /// OPTION (…) dentro de un bucle: la expresión que da los textos al ejecutar.
    pub opciones_de: Option<String>,
    /// Enumeración de CHOICE_ENUM y OPTIONMENU_ENUM.
    pub enumeracion: Option<String>,
    /// CHOICEx (…, 0): el valor empieza en 0.
    pub resta: i64,
    /// LISTNUMSTR admite textos que no están en la lista.
    pub fuera_de_lista: bool,
    /// CHOICESTR, OPTIONMENUSTR…: guarda el texto y no exige que sea una de las opciones.
    pub texto: bool,
}
pub struct Funcion {
    pub nombre: String, pub tipo: String, pub archivo: String, pub linea: u32,
    pub titulo: Option<String>, pub modelo: String,
    /// DO_ALTERNATIVE: la función con los argumentos de antes. En FORM_SAVE, la extensión.
    pub alternativa: Option<String>,
    pub campos: Vec<Campo>,
}
pub struct Orden { pub ventana: String, pub menu: String, pub clases: Vec<(String, i64)>, pub titulo: Option<String>, pub profundidad: i64, pub oculta: bool, pub funcion: Option<String>, pub donde: String }
pub struct Enumeracion { pub min: i64, pub omision: i64, pub valores: Vec<(i64, String, bool)> }
impl Enumeracion {
    pub fn texto(&self, v: i64) -> &str { self.valores.iter().find(|x| x.0 == v && !x.2).map_or("", |x| &x.1) }
}
#[derive(Default)]
pub struct Registro {
    pub funciones: HashMap<String, Funcion>, pub menus: Vec<Orden>, pub acciones: Vec<Orden>, pub enumeraciones: HashMap<String, Enumeracion>,
    pub reconocedores: Vec<String>, pub clases: Vec<(String, String)>,
}

/// Nombre de un campo: la etiqueta sin paréntesis ni dos puntos, de 100 letras como mucho (UiField_create).
pub fn nombre_de_campo(etiqueta: &str) -> String {
    let mut s: String = etiqueta.chars().take(100).collect();
    if let Some(i) = s.find('(') { s.truncate(i); if s.ends_with(' ') { s.pop(); } }
    if s.ends_with(':') { s.pop(); }
    s
}
pub fn registro() -> &'static Registro {
    static R: OnceLock<Registro> = OnceLock::new();
    R.get_or_init(lee)
}
pub(crate) fn deshaz(s: &str) -> String {
        if !s.contains('\\') { return s.to_string(); }
        let (mut t, mut c) = (String::new(), s.chars());
        while let Some(k) = c.next() { t.push(if k == '\\' { match c.next() { Some('n') => '\n', Some('t') => '\t', Some(k) => k, None => '\\' } } else { k }) }
        t
}
fn lee() -> Registro {
    let mut r = Registro::default();
    let quiza = |s: &str| if s == "\\N" { None } else { Some(deshaz(s)) };
    let (mut f, mut e) = (String::new(), String::new());
    for l in include_str!("registro.txt").lines() {
        if l.starts_with('#') { continue; }
        let c: Vec<&str> = l.split('\t').collect();
        let n = |i: usize| c[i].parse::<i64>().unwrap_or(0);
        match c[0] {
            "F" => { f = c[1].into(); r.funciones.insert(f.clone(), Funcion { nombre: f.clone(), tipo: c[2].into(), archivo: c[3].into(), linea: n(4) as u32, titulo: quiza(c[5]), modelo: c[6].into(), alternativa: quiza(c[7]).filter(|s| !s.is_empty()), campos: vec![] }); }
            "f" => {
                use Tipo::*;
                let t = c[1];
                let tipo = match t {
                    "REAL" => Real, "REAL_OR_UNDEFINED" => RealOrUndefined, "NONNEGATIVE" => Nonnegative, "POSITIVE" => Positive, "INTEGER" => Integer, "NATURAL0" => Natural0, "NATURAL1" => Natural1,
                    "WORD" => Word, "SENTENCE" => Sentence, "COLOUR" => Colour, "CHANNEL" => Channel, "TEXT" => Text, "FORMULA" => Formula, "INFILE" => Infile, "OUTFILE" => Outfile, "FOLDER" => Folder,
                    "REALVECTOR" => RealVector, "POSITIVEVECTOR" => PositiveVector, "INTEGERVECTOR" => IntegerVector, "NATURAL0VECTOR" => Natural0Vector, "NATURAL1VECTOR" => Natural1Vector,
                    "REALMATRIX" => RealMatrix, "STRINGARRAY" => StringArray, "BOOLEAN" => Boolean, "LIST" | "LISTSTR" | "LISTNUMSTR" => List,
                    _ if t.starts_with("CHOICE") || t.starts_with("OPTIONMENU") => Choice, _ => panic!("tipo de campo {t}"),
                };
                let extra = c.get(5).copied().unwrap_or("");
                let en = t.contains("_ENUM");
                r.funciones.get_mut(&f).expect("campo sin función").campos.push(Campo {
                    etiqueta: deshaz(c[3]),
                    tipo, variable: c[2].into(), nombre: nombre_de_campo(&deshaz(c[3])), omision: deshaz(c[4]), opciones: vec![], opciones_de: if tipo == List { Some(extra.into()) } else { None },
                    enumeracion: en.then(|| extra.into()), resta: if tipo == Choice && !en && extra != "1" { 1 } else { 0 }, fuera_de_lista: t == "LISTNUMSTR", texto: t.ends_with("STR"),
                });
            }
            "o" | "ox" => {
                let k = r.funciones.get_mut(&f).and_then(|f| f.campos.last_mut()).expect("opción sin campo");
                if c[0] == "o" { k.opciones.push(deshaz(c[1])) } else { k.opciones_de = Some(c[1].into()) }
            }
            "E" => { e = c[1].into(); r.enumeraciones.insert(e.clone(), Enumeracion { min: n(2), omision: n(3), valores: vec![] }); }
            "e" => r.enumeraciones.get_mut(&e).expect("valor sin enumeración").valores.push((n(1), deshaz(c[2]), c[3] == "1")),
            "M" => {
                let o = Orden { ventana: c[1].into(), menu: c[2].into(), clases: vec![], titulo: quiza(c[3]), profundidad: n(4), oculta: c[5] == "1", funcion: quiza(c[6]), donde: c[7].into() };
                r.menus.push(o);
            }
            "A" => r.acciones.push(Orden { ventana: String::new(), menu: String::new(), titulo: quiza(c[1]), profundidad: n(2), oculta: c[3] == "1", funcion: quiza(c[4]), donde: c[5].into(),
                clases: c[6..].chunks(2).map(|x| (x[0].to_string(), x[1].parse().unwrap_or(0))).collect() }),
            "R" => r.reconocedores.push(c[1].into()),
            "K" => r.clases.push((c[1].into(), c[2].into())),
            _ => panic!("línea del registro: {l}"),
        }
    }
    // melder/melder_enums.h: registro.txt procede de la rama Linux.
    #[cfg(windows)]
    {
        r.enumeraciones.get_mut("kMelder_inputSoundSystem").unwrap().valores =
            vec![(1, "MME via PortAudio".into(), false)];
        r.enumeraciones.get_mut("kMelder_outputSoundSystem").unwrap().valores =
            vec![(1, "MME".into(), false), (2, "MME via PortAudio".into(), false)];
    }
    r
}

/// Los valores que en la fuente se calculan al hacer el formulario.
pub fn calculado(e: &str) -> String {
    let e = e.trim();
    let hilos = || std::thread::available_parallelism().map_or(1, |n| n.get()) / 2;
    let casa = || { let mut h = std::env::var("USERPROFILE").unwrap_or_default(); if !h.ends_with('\\') { h.push('\\') } h }; // en Windows, sin el *.wav
    if let Some(s) = e.strip_prefix("( U\"") { return s.trim_end_matches("\" )").into(); }
    match e {
        "VadDefaults :: speechThreshold" => "0.5", "VadDefaults :: minNonSpeechDuration" => "0.1", "VadDefaults :: minSpeechDuration" => "0.25", "VadDefaults :: speechPad" => "0.0",
        "VadDefaults :: nonSpeechLabel" | "DiarizationDefaults :: nonSpeechLabel" => "", "VadDefaults :: speechLabel" | "DiarizationDefaults :: speechLabel" => "speech",
        "DiarizationDefaults :: maxNumSpeakers" => "2", "DiarizationDefaults :: clusterThreshold" => "0.7", "DiarizationDefaults :: segmentationStep" => "0.1",
        "DiarizationDefaults :: allowOverlap" | "TranscriptionDefaults :: includeWords" | "TranscriptionDefaults :: useVad" => "1", "TranscriptionDefaults :: includeDiarization" => "0",
        "U\"\" stringize ( kMelderAudio_outputSilenceBefore_DEFAULT )" => "0.0", "U\"\" stringize ( kMelderAudio_outputSilenceAfter_DEFAULT )" => "0.1",
        "defaultGlob" => return casa(),
        _ if e.contains("DiarizationDefaults :: n_threads") || e.contains("TranscriptionDefaults :: n_threads") => return format!("(“auto” is {} on this computer)", hilos()),
        _ if e.contains("MelderFile_peekPath ( & file )") => return format!("to {}\\Praat\\Tracing.txt.", std::env::var("APPDATA").unwrap_or_default()),
        _ => panic!("valor sin traducir: {e}"),
    }.into()
}
