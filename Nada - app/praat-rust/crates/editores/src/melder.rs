// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo de melder/ que usan los editores: Melder_cat, límites, la ventana Info y el sonido. Copyright (C) 1992-2026 Paul Boersma.
use crate::*;
use praat_melder::ftoa;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// MelderArg: lo que admite Melder_cat.
pub trait Arg { fn arg(&self) -> String; }
impl Arg for str { fn arg(&self) -> String { self.into() } }
impl Arg for String { fn arg(&self) -> String { self.clone() } }
impl Arg for f64 { fn arg(&self) -> String { ftoa::double(*self) } }
impl Arg for char { fn arg(&self) -> String { self.to_string() } }
impl Arg for MelderColour { fn arg(&self) -> String { praat_ordenes::ui::Color { red: self.red, green: self.green, blue: self.blue, transparency: 0.0 }.nombre() } }
impl<T: Arg> Arg for Option<T> { fn arg(&self) -> String { self.as_ref().map_or(String::new(), |x| x.arg()) } }
impl<T: Arg + ?Sized> Arg for &T { fn arg(&self) -> String { (*self).arg() } }
/// Un bool sale como un int: «1» o «0», no «yes» o «no».
impl Arg for bool { fn arg(&self) -> String { (*self as i32).to_string() } }
macro_rules! enteros { ($($t:ty)*) => { $(impl Arg for $t { fn arg(&self) -> String { self.to_string() } })* } }
enteros!(i64 i32 usize);
#[macro_export]
macro_rules! cat { ($($x:expr),* $(,)?) => { [$($crate::Arg::arg(&$x)),*].concat() } }

#[macro_export]
macro_rules! Melder_clip { ($a:expr, $x:expr, $b:expr) => {{ let (a, b) = ($a, $b); if $x < a { $x = a } else if $x > b { $x = b } }} }
#[macro_export]
macro_rules! Melder_clipLeft { ($a:expr, $x:expr) => {{ let a = $a; if $x < a { $x = a } }} }
#[macro_export]
macro_rules! Melder_clipRight { ($x:expr, $b:expr) => {{ let b = $b; if $x > b { $x = b } }} }
#[macro_export]
macro_rules! swap { ($a:expr, $b:expr) => {{ let (a, b) = ($a, $b); $a = b; $b = a; }} }
#[macro_export]
macro_rules! Melder_sort { ($a:expr, $b:expr) => { if $a > $b { $crate::swap!($a, $b) } } }
pub fn Melder_clipped<T: PartialOrd>(a: T, x: T, b: T) -> T { if x < a { a } else if x > b { b } else { x } }
pub fn Melder_clippedLeft<T: PartialOrd>(a: T, x: T) -> T { if x < a { a } else { x } }
pub fn Melder_clippedRight<T: PartialOrd>(x: T, b: T) -> T { if x > b { b } else { x } }
#[track_caller]
pub fn Melder_assert(si: bool) { assert!(si) }

pub const undefined: f64 = f64::NAN;
pub fn isdefined(x: f64) -> bool { x.is_finite() }
pub fn isundef(x: f64) -> bool { !x.is_finite() }
pub fn fabs(x: f64) -> f64 { x.abs() }
pub use praat_numeros::cmath::{exp, log, log10};
pub fn sqrt(x: f64) -> f64 { x.sqrt() }
pub fn round(x: f64) -> f64 { x.round() }
pub fn min(a: f64, b: f64) -> f64 { if b < a { b } else { a } }
pub fn max(a: f64, b: f64) -> f64 { if a < b { b } else { a } }

pub fn Melder_fixed(x: f64, p: i64) -> String { ftoa::fixed(x, p) }
pub fn Melder_double(x: f64) -> String { ftoa::double(x) }
pub fn Melder_single(x: f64) -> String { ftoa::single(x) }
pub fn Melder_half(x: f64) -> String { ftoa::half(x) }
pub fn Melder_integer(x: i64) -> String { x.to_string() }
pub fn Melder_boolean(x: bool) -> &'static str { ftoa::boolean(x) }
pub fn Melder_percent(x: f64, p: i64) -> String { ftoa::percent(x, p) }
pub fn Melder_atof(s: &str) -> f64 { ftoa::atof(s) }
pub use praat_ordenes::comun::{Melder_iceiling, Melder_ifloor, Melder_iround};
/// factor * colour: más oscuro hasta 1 y más claro por encima.
pub fn por(factor: f64, c: MelderColour) -> MelderColour { let f = |x: f64| if factor <= 1.0 { x * factor } else { 1.0 - (1.0 - x) / factor }; colour(f(c.red), f(c.green), f(c.blue)) }
/// Un color para praat-graficos.
pub fn rgb(c: MelderColour) -> [f64; 3] { [c.red, c.green, c.blue] }
pub const Function_UNIT_TEXT_SHORT: i64 = 0x1;
pub const Function_UNIT_TEXT_GRAPHICAL: i64 = 0x2;
/// En Windows, el carácter de alarma a stderr: una ventana sin consola no suena.
pub fn Melder_beep() { eprint!("\x07") }
pub const Melder_MAROON: MelderColour = colour(0.5, 0.0, 0.0);
pub const Melder_LIME: MelderColour = colour(0.0, 1.0, 0.0);
pub const Melder_PINK: MelderColour = colour(1.0, 0.75, 0.75);

// La ventana Info. El texto se junta en praat-ordenes, porque allí escriben los informes de los objetos.
// Cada orden llamada por un guion puede abrir Info (incluso con un resultado
// vacío) o no escribir nada. No mezclar su respuesta con la ventana visible.
thread_local! {
    static RESPUESTAS: RefCell<Vec<Option<String>>> = const { RefCell::new(Vec::new()) };
}
pub(crate) fn respuesta_de_editor<T>(f: impl FnOnce() -> T) -> (T, Option<String>) {
    struct Marco;
    impl Drop for Marco {
        fn drop(&mut self) { RESPUESTAS.with(|r| { r.borrow_mut().pop(); }); }
    }
    RESPUESTAS.with(|r| r.borrow_mut().push(None));
    let _marco = Marco;
    let resultado = f();
    let texto = RESPUESTAS.with(|r| r.borrow_mut().last_mut().and_then(Option::take));
    (resultado, texto)
}
fn recoge_respuesta() -> bool {
    RESPUESTAS.with(|r| {
        let mut pila = r.borrow_mut();
        let Some(Some(texto)) = pila.last_mut() else { return false };
        texto.push_str(&praat_ordenes::comun::info_escrita());
        true
    })
}
/// Lo último que se ha escrito en Info.
pub fn Melder_getInfo() -> String { info_entera() }
fn recoge() { let t = praat_ordenes::comun::info_escrita(); if !t.is_empty() { pon_info_entera(info_entera() + &t, false) } }
/// Melder_clearInfo: vacía la ventana.
pub fn Melder_clearInfo() { recoge(); pon_info_entera(String::new(), true) }
pub fn MelderInfo_open() {
    if !recoge_respuesta() { recoge() }
    if RESPUESTAS.with(|r| {
        let mut pila = r.borrow_mut();
        let Some(actual) = pila.last_mut() else { return false };
        *actual = Some(String::new());
        true
    }) { return }
    pon_info_entera(String::new(), false)
}
pub fn MelderInfo_write(s: &str) { praat_ordenes::comun::MelderInfo_write(s) }
pub fn MelderInfo_writeLine(s: &str) { praat_ordenes::comun::MelderInfo_writeLine(s) }
pub fn MelderInfo_drain() { if !recoge_respuesta() { recoge(); pon_info_entera(info_entera(), true) } }
pub fn MelderInfo_close() {
    if recoge_respuesta() { return }
    recoge();
    // Lo que acaba sin salto de línea recibe uno.
    let mut t = info_entera();
    if !t.ends_with('\n') { t.push('\n') }
    pon_info_entera(t, true)
}
pub fn Melder_information(s: &str) { MelderInfo_open(); MelderInfo_write(s); MelderInfo_close() }

#[path = "reproduccion.rs"]
mod reproduccion;
pub use reproduccion::*;

// El sonido: quien lo use pone el altavoz.
pub const MelderAudio_IMPLICIT: bool = false;
pub const MelderAudio_EXPLICIT: bool = true;
/// Phase 1 al empezar, 2 mientras suena y 3 al acabar, con el principio, el final y el momento. Devuelve 0 para parar.
pub type Aviso = Rc<dyn Fn(i32, f64, f64, f64) -> i32>;
pub trait Altavoz {
    fn toca_seleccion(&self, sonido: &praat_objetos::clases::Sound, a: f64, b: f64, _espera: bool) -> R<()> {
        self.toca(sonido, a, b, None);
        Ok(())
    }
    fn toca_pcm(&self, _: ReproduccionPcm, _: Option<Aviso>, _: bool) -> R<()> {
        throw("This audio output does not support LongSound.")
    }
    fn toca_con_aviso(&self, sonido: &praat_objetos::clases::Sound, tmin: f64, tmax: f64, aviso: Aviso) -> R<()> {
        self.toca(sonido, tmin, tmax, Some(aviso));
        Ok(())
    }
    fn toca(&self, sonido: &praat_objetos::clases::Sound, tmin: f64, tmax: f64, aviso: Option<Aviso>);
    fn suena(&self) -> bool;
    fn para(&self, explicito: bool);
    // melder/melder_audio.cpp y Sound_and_LongSound: los botones de grabar del manual.
    fn graba(&self, _duracion: f64) {}
    fn toca_lo_grabado(&self) {}
    fn publica_lo_tocado(&self) {}
    fn graba_de_archivo(&self, _archivo: &str) {}
}
thread_local! { static ALTAVOZ: RefCell<Option<Rc<dyn Altavoz>>> = RefCell::default(); static PARADO_A_MANO: Cell<bool> = const { Cell::new(false) }; }
pub fn pon_altavoz(a: Option<Rc<dyn Altavoz>>) { ALTAVOZ.with(|x| *x.borrow_mut() = a) }
pub(crate) fn altavoz() -> Option<Rc<dyn Altavoz>> { ALTAVOZ.with(|a| a.borrow().clone()) }
pub fn Sound_playPart(me: &praat_objetos::clases::Sound, tmin: f64, tmax: f64, aviso: Option<Aviso>) { PARADO_A_MANO.set(false); if let Some(a) = altavoz() { a.toca(me, tmin, tmax, aviso) } }
pub fn Sound_play(me: &praat_objetos::clases::Sound, aviso: Option<Aviso>) {
    Sound_playPart(me, me.xmin, me.xmax, aviso);
}
pub(crate) fn Sound_play_con_aviso(me: &praat_objetos::clases::Sound, aviso: Aviso) -> R<()> {
    PARADO_A_MANO.set(false);
    if let Some(salida) = altavoz() { salida.toca_con_aviso(me, me.xmin, me.xmax, aviso)?; }
    Ok(())
}
pub(crate) fn Sound_play_seleccion(me: &praat_objetos::clases::Sound, a: f64, b: f64, espera: bool) -> R<()> {
    PARADO_A_MANO.set(false);
    if let Some(salida) = altavoz() { salida.toca_seleccion(me, a, b, espera)?; }
    Ok(())
}
pub fn LongSound_playPart(me: &mut praat_objetos::longsound::LongSound, tmin: f64, tmax: f64, aviso: Option<Aviso>, espera: bool) -> R<()> {
    MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
    if let Some(a) = altavoz() {
        if let Some(pcm) = prepara_ventana_larga(me, tmin, tmax)? {
            a.toca_pcm(pcm, aviso, espera).context(|| format!("{}: not played.", praat_ordenes::comun::messageName(me)))?;
        }
    }
    Ok(())
}
pub fn Melder_record(duracion: f64) { if let Some(a) = altavoz() { a.graba(duracion) } }
pub fn Melder_play() { if let Some(a) = altavoz() { a.toca_lo_grabado() } }
pub fn Melder_publishPlayed() { if let Some(a) = altavoz() { a.publica_lo_tocado() } }
pub fn Melder_recordFromFile(archivo: &str) { if let Some(a) = altavoz() { a.graba_de_archivo(archivo) } }
pub fn MelderAudio_isPlaying() -> bool { altavoz().is_some_and(|a| a.suena()) }
pub fn MelderAudio_stopWasExplicit() -> bool { PARADO_A_MANO.get() }
pub fn MelderAudio_stopPlaying(explicito: bool) { PARADO_A_MANO.set(explicito); if let Some(a) = altavoz() { if a.suena() { a.para(explicito) } } }
/// Los archivos se escriben y se borran como los de los guiones.
pub struct Disco;
impl praat_interprete::anfitrion::Anfitrion for Disco { fn escribe_info(&self, _: &str) {} fn aviso(&self, _: &str) {} }
/// MelderFile_readText
pub fn MelderFile_readText(file: &std::path::Path) -> R<String> {
    use praat_interprete::anfitrion::Anfitrion;
    let f = file.to_string_lossy();
    (|| -> R<String> {
        let d = Disco.lee_archivo(&f)?;
        let nulos = if d.starts_with(&[0xfe, 0xff]) || d.starts_with(&[0xff, 0xfe]) { 0 } else { d.iter().filter(|b| **b == 0).count() };
        if nulos > 0 { Melder_warning(&cat!("Ignored ", nulos, " null bytes in text file “", f.as_ref(), "”.")) }
        Ok(praat_melder::readtext::decode(&d)?.into_iter().collect())
    })().context(|| cat!("Error reading file “", f.as_ref(), "”."))
}
/// MelderFile_writeText_e con la codificación de siempre: UTF-8 y finales de línea de Windows.
pub fn MelderFile_writeText(file: &std::path::Path, text: &str) -> R<()> { praat_interprete::anfitrion::Anfitrion::escribe_texto(&Disco, &file.to_string_lossy(), text) }
/// Data_writeToTextFile, con la codificación de siempre: UTF-8 y finales de línea de Windows.
pub fn Data_writeToTextFile(me: &dyn Data, file: &std::path::Path) -> R<()> {
    let b = praat_objetos::data::write_to_text(me, true, praat_melder::writefile::OutputEncoding::Utf8, true)?;
    praat_interprete::anfitrion::Anfitrion::escribe_bytes(&Disco, &file.to_string_lossy(), &b)
}
