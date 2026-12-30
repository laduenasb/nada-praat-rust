// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/praatM.h: lo que hacen las macros FORM, FORM_READ, FORM_SAVE, DIRECT, OK y DO cuando la orden viene de una ventana. Copyright (C) 1992-2026 Paul Boersma.
//! Los formularios están en ../formularios.txt, sacado de los praat_*.cpp por ../../generar/formularios.py. Como la variable estática
//! de C++, cada uno se hace la primera vez que se pide y guarda lo escrito. La orden se ejecuta con los valores de sus campos.
use crate::*;
use praat_melder::tensor::Mat;
use praat_ordenes::ui::Valor;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Formulario { pub funcion: &'static str, pub tipo: &'static str, pub titulo: String, pub ayuda: Option<String>, pub extension: Option<String>, lineas: Vec<Vec<&'static str>> }
thread_local! {
    static AJUSTA_EDITOR: std::cell::Cell<Option<fn(&str, UiForm)>> = const { std::cell::Cell::new(None) };
    static TODOS: HashMap<&'static str, Rc<Formulario>> = lee();
    static HECHOS: RefCell<HashMap<&'static str, UiForm>> = RefCell::default();
    /// La última vez que se pidió cada orden: si era del menú dinámico y con qué título.
    static PEDIDAS: RefCell<HashMap<&'static str, (bool, String)>> = RefCell::default();
}
/// `\N` es nulo.
fn texto(s: &str) -> Option<String> {
    if s == "\\N" { return None; }
    let mut r = String::with_capacity(s.len());
    let mut c = s.chars();
    while let Some(x) = c.next() { r.push(if x != '\\' { x } else { match c.next() { Some('n') => '\n', Some('t') => '\t', Some(y) => y, None => '\\' } }) }
    Some(r)
}
pub(crate) fn filas(s: &'static str) -> impl Iterator<Item = Vec<&'static str>> { s.lines().filter(|l| !l.is_empty()).map(|l| l.split('\t').collect()) }
fn lee() -> HashMap<&'static str, Rc<Formulario>> {
    let mut r: Vec<Formulario> = vec![];
    for c in filas(include_str!("../formularios.txt")) {
        if c[0].starts_with('#') { continue; }
        if c[0] == "F" { r.push(Formulario { funcion: c[1], tipo: c[2], titulo: texto(c[3]).unwrap_or_default(), ayuda: texto(c[4]), extension: texto(c[5]), lineas: vec![] }) } else { r.last_mut().expect("F").lineas.push(c) }
    }
    r.into_iter().map(|f| (f.funcion, Rc::new(f))).collect()
}
pub fn formulario(funcion: &str) -> Option<Rc<Formulario>> { TODOS.with(|t| t.get(funcion).cloned()) }
pub fn formularios() -> Vec<&'static str> { let mut v: Vec<_> = TODOS.with(|t| t.keys().copied().collect()); v.sort(); v }
/// El formulario ya hecho de una orden, o nulo.
pub fn praat_formularioDe(funcion: &str) -> UiForm { HECHOS.with(|h| h.borrow().get(funcion).copied()).unwrap_or_default() }
pub(crate) fn olvida_formularios() { HECHOS.with(|h| h.borrow_mut().clear()); PEDIDAS.with(|p| p.borrow_mut().clear()) }

/// Los valores que en la fuente se calculan al hacer el formulario.
fn calculado(e: &str) -> String {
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
/// `{ U"a" , U"b" }`
fn textosDeC(e: &str) -> Vec<String> { e.split('"').skip(1).step_by(2).map(|s| texto(s).unwrap_or_default()).collect() }
/// `autoMAT ( { { 1 , 2 } , { 3 , - 4 } } )`
fn matrizDeC(e: &str) -> Mat<f64> {
    let filas: Vec<Vec<f64>> = e.split('{').skip(2).map(|f| f.split('}').next().unwrap().split(',').map(|x| x.replace(' ', "").parse().expect("número")).collect()).collect();
    Mat { nrow: filas.len(), ncol: filas[0].len(), cells: filas.concat() }
}
fn omision(e: &str, opciones: impl FnOnce() -> Vec<String>) -> i64 {
    if let Ok(n) = e.parse() { return n; }
    if e.contains("NUMfindFirst") { let quiere = e.split('"').nth(1).unwrap_or(""); return opciones().iter().position(|o| o == quiere).map_or(1, |i| i as i64 + 1); }
    1 // kArt_muscle::LUNGS, y el idioma de la transcripción
}
fn lista_de(e: &str) -> R<Vec<String>> { praat_ordenes::anfitrion::lista_de(e.strip_suffix(" [ i ]").filter(|x| !x.contains('(')).unwrap_or(e)) }
/// Los campos, en su orden. Falla si una lista no se puede conocer.
pub fn UiForm_deFormulario(f: &Formulario, parent: GuiWindow, invokingButtonTitle: &str, ok: UiCallback) -> R<UiForm> {
    use Tipo::*;
    let me = UiForm_create(parent, &f.titulo, ok, Some(invokingButtonTitle), f.ayuda.as_deref());
    for c in &f.lineas {
        match c[0] {
            "o" => { UiForm_addOption(me, &texto(c[1]).unwrap_or_default()); }
            "ox" => for o in lista_de(c[1])? { UiForm_addOption(me, &o); },
            "f" => {
                let (v, e, crudo) = (c[2], texto(c[3]).unwrap_or_default(), c.get(4).copied().unwrap_or(""));
                let valor = || match crudo.strip_prefix('=') { Some(x) => calculado(x), None => texto(crudo).unwrap_or_default() };
                let lineas = c.get(5).and_then(|n| n.parse().ok()).unwrap_or(1);
                match c[1] {
                    t @ ("COMMENT" | "HEADING" | "CAPTION") => { UiForm_addComentario(me, match t { "HEADING" => HEADING, "CAPTION" => CAPTION, _ => COMMENT }, v, &match c[3].strip_prefix('=') { Some(x) => calculado(x), None => e })?; }
                    "BOOLEAN" => { UiForm_addBoolean(me, v, &e, valor() == "1")?; }
                    t @ ("CHOICE" | "OPTIONMENU") => {
                        let base = match (f.funcion, v) {
                            ("GRAPHICS_PostScript_settings", "greyResolution" | "fontChoiceStrategy") |
                            ("SETTINGS__SoundPlayingSettings", "maximumAsynchronicity") |
                            ("SETTINGS__CjkFontStyleSettings", "cjkFontStyle") => 0,
                            _ => 1,
                        };
                        // melder_enums.h elige la codificación de reserva por plataforma.
                        // El registro común conserva el valor de Unix (ISO Latin-1).
                        let inicial = if f.funcion == "SETTINGS__TextReadingSettings" && v == "encodingOf8BitTextFiles" {
                            praat_melder::readtext::InputEncoding::DEFAULT as i64
                        } else { omision(crudo, Vec::new) };
                        UiForm_addOpciones(me, if t == "CHOICE" { CHOICE } else { OPTIONMENU }, v, &e, inicial, base)?;
                    }
                    "LIST" => { let l = lista_de(c[6])?; let i = omision(crudo, || l.clone()); UiForm_addList(me, v, &e, l, i)?; }
                    "REALMATRIX" => { UiForm_addRealMatrix(me, v, &e, matrizDeC(crudo), lineas)?; }
                    "STRINGARRAY" => { UiForm_addStringArray(me, v, &e, textosDeC(&texto(crudo).unwrap_or_default()), lineas)?; }
                    t => {
                        let tipo = Tipo::de_nombre(t).unwrap_or_else(|| panic!("campo {t}"));
                        if tipo.esVector() { UiForm_addVector(me, tipo, v, &e, if c[6] == "RANGES_" { 2 } else { 1 }, &valor(), lineas)? } else { UiForm_addTexto(me, tipo, v, &e, &valor(), lineas)? };
                    }
                }
            }
            _ => (), // s: ver `ajusta`
        }
    }
    Ok(me)
}
/// Lo que va entre OK y DO: lo que se pone cada vez que se enseña el formulario. Los que faltan están en PENDIENTE.md.
pub fn praat_pon_ajustes_editor(ajusta: fn(&str, UiForm)) { AJUSTA_EDITOR.set(Some(ajusta)); }
fn ajusta(funcion: &str, me: UiForm) -> R<()> {
    if let Some(f) = AJUSTA_EDITOR.get() { f(funcion, me); }
    let elegido = || programa().objetos().into_iter().filter(|o| o.seleccionado).map(|o| o.nombre).last();
    match funcion {
        "WINDOW_Art_viewAndEdit" => {
            let (_, obj) = articulacion_seleccionada()?;
            let datos = obj.borrow();
            let Some(art) = datos.as_any().downcast_ref::<praat_objetos::clases::Art>()
                else { return throw("Selection changed!"); };
            for i in 1..=praat_objetos::enums::kArt_muscle::MAX.0 {
                UiForm_setReal(me, &format!("muscles[{i}]"), art.art[i as usize]);
            }
        }
        "GRAPHICS_PostScript_settings" => {
            let (directo, gris, fuente) = AJUSTES_POSTSCRIPT.get();
            UiForm_setBoolean(me, "allowDirectPostscript", directo);
            UiForm_setOption(me, "greyResolution", gris + 1);
            UiForm_setOption(me, "fontChoiceStrategy", fuente + 1);
        }
        "SETTINGS__CjkFontStyleSettings" => UiForm_setOption(me, "cjkFontStyle", cjkFontStyle() + 1),
        "SETTINGS__TextReadingSettings" => {
            let nombre = praat_melder::readtext::Melder_getInputEncoding().text();
            UiForm_setOption(me, "encodingOf8BitTextFiles", praat_objetos::enums::kMelder_textInputEncoding::value(nombre).0);
        }
        "SETTINGS__TextWritingSettings" => {
            let nombre = praat_ordenes::guarda::codificacion_texto();
            UiForm_setOption(me, "outputEncoding", praat_objetos::enums::kMelder_textOutputEncoding::value(nombre).0);
        }
        "MODIFY_Rename" | "NEW1_Copy" => if let Some(n) = elegido() { UiForm_setString(me, "newName", &n) },
        "HELP_SaveManualToHtmlFolder" => UiForm_setString(me, "folder", &std::env::current_dir().unwrap_or_default().display().to_string()),
        "CREATE_ONE__SpeechRecognizer_create" | "MODIFY_TextGrid_Sound_transcribeInterval" => return throw("Pendiente de conectar: los modelos de reconocimiento de voz."),
        f if f.starts_with("GRAPHICS_") => praat_picture_ajusta(f, me),
        _ => (),
    }
    Ok(())
}
/// Los valores de un formulario con el nombre de su variable.
pub type Valores = Vec<(String, Valor)>;
/// Ejecuta la orden de verdad: aquí si es de las ventanas y, si no, en el programa.
fn hazla(funcion: &'static str, dia: UiForm, valores: Valores, args: &[praat_interprete::ejecucion::Stackel]) -> R<()> {
    let (accion, titulo) = PEDIDAS.with(|p| p.borrow().get(funcion).cloned()).unwrap_or_default();
    let r = match praat_orden_propia(funcion, &valores).or_else(|| praat_picture_orden(funcion, dia, &valores)) {
        Some(r) => r,
        None => {
            // Una misma función puede tener otro título para lo que ahora está seleccionado.
            let vigente = if accion { praat_actions().into_iter().find(|a| a.executable && a.callback.as_deref() == Some(funcion)).map(|a| a.titulo().to_string()) } else { None };
            programa().ejecuta(accion, &vigente.unwrap_or(titulo), funcion, args)
        }
    };
    praat_updateSelection();
    praat_picture_actualiza(funcion);
    r
}
/// Lo que hace la función de una orden cuando la llama una ventana: sin formulario la ejecuta; con él, lo enseña.
/// Con `isModified` (una tecla pulsada al elegirla) lo enseña y pulsa OK.
pub fn praat_llama(accion: bool, funcion: &str, titulo: &str, isModified: bool) -> R<()> {
    let clave: &'static str = nombre_fijo(funcion);
    PEDIDAS.with(|p| p.borrow_mut().insert(clave, (accion, titulo.into())));
    if matches!(funcion, "DO_Quit" | "menu_cb_quit") { return DO_Quit(); }
    let Some(f) = formulario(funcion) else { return hazla(clave, nulo(), vec![], &[]) };
    let mut dia = praat_formularioDe(funcion);
    if dia.nulo() {
        dia = match f.tipo {
            "FORM_READ" => UiInfile_create(topShell(), &f.titulo, Rc::new(move |d| lee_archivo(clave, d)), titulo, f.ayuda.as_deref(), f.extension.as_deref() == Some("true")),
            "FORM_SAVE" => UiOutfile_create(topShell(), &f.titulo, Rc::new(move |d| lee_archivo(clave, d)), titulo, f.ayuda.as_deref()),
            _ => { let d = UiForm_deFormulario(&f, topShell(), titulo, Rc::new(move |d| hazla(clave, d, UiForm_valores(d), &UiForm_stackels(d))))?; UiForm_finish(d); d }
        };
        HECHOS.with(|h| { h.borrow_mut().insert(clave, dia); })
    }
    match f.tipo {
        "FORM_READ" => { UiInfile_do(dia); Ok(()) }
        "FORM_SAVE" => praat_write_do(dia, f.extension.as_deref()),
        _ => { ajusta(funcion, dia)?; UiForm_do(dia, isModified) }
    }
}
fn lee_archivo(funcion: &'static str, dia: UiForm) -> R<()> {
    let s = UiFile_getFile(dia).display().to_string();
    hazla(funcion, dia, vec![("file".into(), Valor::Texto(s.clone()))], &[praat_interprete::ejecucion::Stackel::Texto(s)])
}
/// Los nombres de función vienen de menus.txt y son pocos: se guardan para siempre.
fn nombre_fijo(s: &str) -> &'static str {
    thread_local!(static N: RefCell<std::collections::HashSet<&'static str>> = RefCell::default());
    N.with(|n| { let mut n = n.borrow_mut(); if let Some(x) = n.get(s) { return *x; } let x: &'static str = Box::leak(s.to_string().into_boxed_str()); n.insert(x); x })
}
