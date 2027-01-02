// SPDX-License-Identifier: GPL-3.0-or-later
//! El lenguaje de guiones de Praat 7.0.04 (Paul Boersma): sys/Formula, sys/Interpreter y la parte de sys/praat_script que ejecuta órdenes.
//! `Praat` reúne el estado que en C++ es global; lo que el lenguaje pide al programa va por el trait `Anfitrion`.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, clippy::too_many_arguments)]
pub mod ancestros;
pub mod anfitrion;
pub mod atributos;
pub mod ejecucion;
pub mod ejecucion_objetos;
pub mod formula;
pub mod gsl_fdistinv;
pub mod std_sort;
pub mod interprete;
pub mod kar;
pub mod pausa;
pub mod praat_script;
pub mod puente;
#[cfg(target_arch = "x86_64")]
pub mod x87;
pub mod simbolos;

use anfitrion::{Anfitrion, ObjetoEnLista};
use ejecucion::Stackel;
use formula::{Instruccion, VarRef};
use interprete::Interpreter;
use praat_melder::{ftoa, throw, Context, R};
use praat_objetos::thing::Data;
use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Instant};

pub type Obj = Rc<RefCell<Box<dyn Data>>>;
pub type IntRef = Rc<RefCell<Interpreter>>;
pub type MAT = praat_melder::tensor::Mat<f64>;
pub const PRAAT_VERSION_NUM: i64 = 7004;
pub const PRAAT_VERSION_STR: &str = "7.0.04";
pub const PRAAT_YEAR: f64 = 2026.0;
pub const PRAAT_MONTH: f64 = 12.0;
pub const PRAAT_MONTH_STR: &str = "December";
pub const PRAAT_DAY: f64 = 23.0;

/// Redondeo al entero más próximo, con el error del original si no cabe.
pub fn Melder_iround(x: f64) -> R<i64> {
    let y = (x + 0.5).floor();
    if y >= -9223372036854775808.0 && y < 9223372036854775808.0 { return Ok(y as i64); }
    throw(format!("When rounding the real value {}, the result cannot be represented in an integer.", ftoa::double(x)))
}

pub struct Praat {
    pub theInterpreter: Option<IntRef>,
    pub theLocalInterpreter: Option<IntRef>,
    pub theSource: Option<Obj>,
    pub theExpression: Vec<char>,
    pub theLevel: usize,
    pub theExpressionType: [i32; 21],
    pub theOptimize: bool,
    pub lexan: Vec<Instruccion>,
    pub parse: Vec<Instruccion>,
    pub ilexan: usize,
    pub iparse: i64,
    pub ilabel: i64,
    pub numberOfInstructions: i64,
    pub programPointer: i64,
    pub pila: Vec<Stackel>,
    pub nombres: HashMap<&'static str, i64>,
    pub anfitrion: Rc<dyn Anfitrion>,
    /// InterpreterStack: de fuera adentro.
    pub interpretes: Vec<IntRef>,
    /// Los niveles que esperan su segunda pasada (pausa.rs).
    pub(crate) reanudados: Vec<IntRef>,
    /// Carpeta actual. No se toca la del proceso.
    pub carpeta: String,
    pub shellDirectory: String,
    info: String,
    desvios: Vec<String>,
    actual: Option<usize>,
    inicio: Instant,
    ultimo: Instant,
    pub sinAvisos: u32,
    avisados: Vec<(&'static str, u32)>,
}

impl Praat {
    pub fn new(anfitrion: Rc<dyn Anfitrion>) -> Self {
        let carpeta = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let ahora = Instant::now();
        Praat {
            theInterpreter: None, theLocalInterpreter: None, theSource: None, theExpression: vec![], theLevel: 1, theExpressionType: [0; 21], theOptimize: false,
            lexan: vec![], parse: vec![], ilexan: 0, iparse: 0, ilabel: 0, numberOfInstructions: 0, programPointer: 0, pila: vec![],
            nombres: (1..=simbolos::highestInputSymbol).rev().map(|i| (simbolos::NOMBRES[i as usize], i)).collect(),
            anfitrion, interpretes: vec![], reanudados: vec![], shellDirectory: carpeta.clone(), carpeta, info: String::new(), desvios: vec![], actual: None, inicio: ahora, ultimo: ahora, sinAvisos: 0, avisados: vec![],
        }
    }
    /// theInterpreter: el de la fórmula en curso. En una orden de ventana, el intérprete local de las fórmulas.
    pub fn interprete(&self) -> IntRef { self.theInterpreter.clone().or_else(|| self.interpretes.last().cloned()).or_else(|| self.theLocalInterpreter.clone()).expect("no hay intérprete") }
    /// Lo que hace una orden elegida por la persona en una ventana, con `interpreter` nulo en C++: `Melder_checkTrust` no pregunta por ella.
    /// Las fórmulas de sus campos sí tienen intérprete, el local, y a esas se les sigue pidiendo permiso. Nunca se debe llamar desde un guion.
    pub fn sin_interprete<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let (antes, fuera) = (self.theInterpreter.take(), std::mem::take(&mut self.interpretes));
        self.theLocalInterpreter = self.crea_interprete(None, None).ok();
        let r = f(self);
        (self.theInterpreter, self.interpretes) = (antes, fuera);
        r
    }

    // Ventana de información (melder/melder_info.cpp).
    fn bufer(&mut self) -> &mut String { match self.actual { Some(i) => &mut self.desvios[i], None => &mut self.info } }
    pub fn MelderInfo_open(&mut self) { self.bufer().clear(); }
    pub fn MelderInfo_write(&mut self, s: &str) { self.bufer().push_str(s); if self.actual.is_none() { self.anfitrion.escribe_info(s); } }
    pub fn MelderInfo_close(&mut self) { if self.actual.is_none() && !self.info.ends_with('\n') { self.MelderInfo_write("\n"); } self.MelderInfo_drain(); }
    pub fn MelderInfo_drain(&mut self) { if self.actual.is_none() { self.anfitrion.vacia_info(); } }
    pub fn Melder_clearInfo(&mut self) { if self.actual.is_none() { self.info.clear(); } }
    pub fn Melder_getInfo(&self) -> &str { match self.actual { Some(i) => &self.desvios[i], None => &self.info } }
    /// Melder_information: sustituye el contenido y cierra la línea.
    pub fn Melder_information(&mut self, s: &str) { self.MelderInfo_open(); self.MelderInfo_write(s); self.MelderInfo_close(); }
    /// autoMelderDivertInfo. Al acabar, el búfer vuelve a ser el de fuera del todo aunque hubiera desvíos anidados, como en el original.
    pub fn desvia_info<T>(&mut self, inicial: &str, f: impl FnOnce(&mut Self) -> T) -> (T, String) {
        self.desvios.push(inicial.into());
        self.actual = Some(self.desvios.len() - 1);
        let r = f(self);
        self.actual = None;
        (r, self.desvios.pop().unwrap_or_default())
    }

    /// `stopwatch`: segundos desde la última vez.
    pub fn cronometro(&mut self) -> f64 { let ahora = Instant::now(); let x = (ahora - self.ultimo).as_secs_f64(); self.ultimo = ahora; x }
    /// Melder_clock: en Windows, el contador de alta precisión en segundos.
    pub fn reloj(&self) -> f64 {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            extern "system" { fn QueryPerformanceCounter(x: *mut i64) -> i32; fn QueryPerformanceFrequency(x: *mut i64) -> i32; }
            let (mut n, mut f) = (0, 0);
            // SAFETY: las dos funciones solo escriben un i64 en el puntero dado.
            if unsafe { QueryPerformanceCounter(&mut n) != 0 && QueryPerformanceFrequency(&mut f) != 0 } && f > 0 { return n as f64 / f as f64; }
        }
        self.inicio.elapsed().as_secs_f64()
    }

    pub fn Melder_warning(&self, s: &str) { if self.sinAvisos == 0 { self.anfitrion.aviso(s); } }
    /// Una sola vez por cada lugar del programa que avisa, sea cual sea el texto.
    #[track_caller]
    pub fn Melder_warning_once(&mut self, s: &str) {
        let l = std::panic::Location::caller();
        if !self.avisados.contains(&(l.file(), l.line())) { self.avisados.push((l.file(), l.line())); self.Melder_warning(s); }
    }

    // Archivos (melder/melder_files.cpp, rama de Windows).
    fn relativa(&self, path: &str) -> String {
        if let Some(r) = path.strip_prefix("~/") { return format!("{}/{r}", directorio_personal()).replace('/', "\\"); }
        let path = if path.contains('/') && !path.contains("://") { path.replace('/', "\\") } else { path.to_string() };
        if path.contains(':') || path.starts_with("\\\\") || path == "<stdout>" { return path; }
        let sep = if self.carpeta.is_empty() || self.carpeta.ends_with('\\') { "" } else { "\\" };
        format!("{}{sep}{path}", self.carpeta)
    }
    pub fn relativePathToFile(&self, path: &str) -> R<String> { Ok(self.relativa(path)) }
    pub fn relativePathToFolder(&self, path: &str) -> R<String> { Ok(if path == "~" { directorio_personal() } else { self.relativa(path) }) }
    /// El aviso de MelderFile_readText por los bytes nulos, que `decode` quita.
    pub fn avisa_nulos(&self, f: &str, d: &[u8]) {
        let n = if d.starts_with(&[0xfe, 0xff]) || d.starts_with(&[0xff, 0xfe]) { 0 } else { d.iter().filter(|b| **b == 0).count() };
        if n > 0 { self.Melder_warning(&format!("Ignored {} null bytes in text file “{f}”.", n)) }
    }
    pub fn MelderFile_readText(&self, f: &str) -> R<String> {
        (|| { let d = self.anfitrion.lee_archivo(f)?; self.avisa_nulos(f, &d); praat_melder::readtext::decode(&d) })().map(|v| v.into_iter().collect()).context(|| format!("Error reading file “{f}”."))
    }
    pub fn readLinesFromFile_STRVEC(&self, f: &str) -> R<Vec<String>> {
        let t: String = praat_melder::readtext::decode(&self.anfitrion.lee_archivo(f)?)?.into_iter().collect();
        if t.is_empty() { return Ok(vec![]); }
        let mut v: Vec<String> = t.split('\n').map(String::from).collect();
        if t.ends_with('\n') { v.pop(); }
        Ok(v)
    }
    /// autoMelderSetCurrentFolder.
    pub fn en_carpeta<T>(&mut self, carpeta: String, f: impl FnOnce(&mut Self) -> T) -> T {
        let antes = self.carpeta.clone();
        self.pon_carpeta(carpeta);
        let r = f(self);
        self.pon_carpeta(antes);
        r
    }
    /// Melder_setCurrentFolder: también es la carpeta actual del proceso, y con ella abre Praat los nombres que no completa.
    pub fn pon_carpeta(&mut self, carpeta: String) {
        if self.carpeta != carpeta { let _ = std::env::set_current_dir(&carpeta); self.carpeta = carpeta }
    }

    /// Melder_checkTrust: escribir, borrar o lanzar programas exige confianza en el guion.
    pub fn Melder_checkTrust(&self, accion: &str) -> R<()> {
        let Some(i) = self.theInterpreter.as_ref().or(self.interpretes.last()) else { return Ok(()) };
        self.confianza_de(i, accion)
    }
    pub fn confianza_de(&self, i: &IntRef, accion: &str) -> R<()> {
        // gui_trust: con ventana se le pregunta a la persona. Si cancela, `pide_permiso` da el error.
        let guion = i.borrow().script.clone();
        if !guion.as_ref().is_some_and(|s| s.confiado.get()) {
            if let Some(siempre) = self.anfitrion.clone().pide_permiso(guion.as_ref().map(|s| s.ruta.as_str()), accion)? {
                if let Some(s) = guion.filter(|_| siempre) { s.confiado.set(true); }
                return Ok(());
            }
        }
        let i = i.borrow();
        let consejo = |q: &str, r: &str| format!("Use --FULL-TRUST to prevent this message, but of course only if you indeed trust the intentions and skills of the authors of the {q} and of the {r}");
        match &i.script {
            Some(s) if s.confiado.get() => Ok(()),
            Some(s) => throw(format!("The following potentially dangerous action was requested by the script “{}” but is not allowed without --FULL-TRUST:\n\n{accion}\n\n{}", s.ruta, consejo("script", "scripts or notebooks it calls."))),
            None => throw(format!("The following potentially dangerous action was requested but is not allowed without --FULL-TRUST:\n\n{accion}\n\n{}", consejo("script or notebook", "scripts or notebooks it calls."))),
        }
    }

    pub fn praat_findObjectById(&self, id: i64) -> R<ObjetoEnLista> {
        match self.anfitrion.objetos().into_iter().find(|o| o.id == id) { Some(o) => Ok(o), None => throw(format!("No object with number {id}.")) }
    }
    pub fn praat_findObjectByName(&self, nombre: &str) -> R<ObjetoEnLista> {
        if nombre.starts_with(|c: char| c.is_ascii_uppercase()) {
            let Some((clase, dado)) = nombre.split_once(' ') else { return throw(format!("Missing space in object name “{nombre}”.")) };
            let busca = |c: &str| self.anfitrion.objetos().into_iter().rev().find(|o| o.objeto.borrow().class_info().name == c && o.nombre == dado);
            if let Some(o) = busca(clase) { return Ok(o); }
            if let Some(o) = busca(ejecucion_objetos::clase(clase)?.name) { return Ok(o); }
        }
        throw(format!("No object with name “{nombre}”."))
    }

    /// Matrix_formula: calcula cada celda y la deja a la vista de las siguientes; `copia` refleja la celda en la variable de donde salió.
    pub fn Matrix_formula(&mut self, me: &Obj, expresion: &str, i: Option<&IntRef>, copia: Option<&VarRef>) -> R<()> {
        let nombre = ejecucion_objetos::messageName(&**me.borrow());
        (|| {
            self.Formula_compile(i, Some(me.clone()), expresion, formula::EXPRESSION_TYPE_NUMERIC, true)?;
            let (ny, nx) = { let m = me.borrow(); let m = ancestros::como_Matrix(&**m).expect("no es una matriz"); (m.ny, m.nx) };
            for r in 1..=ny {
                for c in 1..=nx {
                    let formula::Resultado::Numero(x) = self.Formula_run(r, c)? else { unreachable!() };
                    if let Some(m) = ancestros::como_Matrix_mut(&mut **me.borrow_mut()) { m.z[(r as usize, c as usize)] = x; }
                    if let Some(v) = copia {
                        let mut v = v.borrow_mut();
                        if v.string.ends_with("##") { Rc::make_mut(&mut v.numericMatrixValue)[(r as usize, c as usize)] = x; } else { Rc::make_mut(&mut v.numericVectorValue)[c as usize - 1] = x; }
                    }
                }
            }
            Ok(())
        })().context(|| format!("{nombre}: formula not completed."))
    }
}
/// Melder_getHomeDir.
pub fn directorio_personal() -> String {
    let v = |n: &str| std::env::var(n).ok().filter(|x| !x.is_empty());
    v("USERPROFILE").or_else(|| v("HOMEDRIVE").map(|d| d + &v("HOMEPATH").unwrap_or_default())).or_else(|| v("HOME")).unwrap_or_default()
}
/// Carpeta de un archivo, en forma canónica (resuelve «..» y «.» sin tocar el disco, como SetCurrentDirectory).
pub fn carpeta_de(archivo: &str) -> String { normaliza(archivo.rfind('\\').map_or("", |i| &archivo[..i])) }
/// La de un guion, para `en_carpeta`.
pub(crate) fn carpeta_de_trabajo(i: &IntRef) -> String { normaliza(&i.borrow().workingDirectory) }
pub fn normaliza(carpeta: &str) -> String {
    let mut v: Vec<&str> = vec![];
    for (i, p) in carpeta.split('\\').enumerate() {
        match p { "." => {} "" if i > 1 => {} ".." if v.len() > 1 => { v.pop(); } p => v.push(p) }
    }
    if v.len() == 1 && v[0].ends_with(':') { return format!("{}\\", v[0]); }
    v.join("\\")
}
