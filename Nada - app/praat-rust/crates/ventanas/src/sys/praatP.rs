// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/praatP.h y sys/praat.h. Copyright (C) 1992-2026 Paul Boersma.
//! Lo que las ventanas piden al resto de Praat (la lista de objetos y las órdenes) va por el rasgo `Programa`.
use crate::*;
use praat_interprete::ejecucion::Stackel;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub const praat_MAXNUM_EDITORS: usize = 5;
pub const praat_MAXNUM_OBJECTS: usize = 10000;
pub const praat_STARTING_UP: i32 = 1;
pub const praat_READING_BUTTONS: i32 = 2;
pub const praat_HANDLING_EVENTS: i32 = 3;
/// La función de las órdenes que añade un guion.
pub const DO_RunTheScriptFromAnyAddedMenuCommand: &str = "DO_RunTheScriptFromAnyAddedMenuCommand";

/// Un objeto de la lista. `nombre` va sin la clase.
#[derive(Clone, PartialEq, Debug)]
pub struct Objeto { pub id: i64, pub clase: String, pub nombre: String, pub seleccionado: bool }
impl Objeto {
    /// FULL_NAME
    pub fn completo(&self) -> String { format!("{} {}", self.clase, self.nombre) }
    /// ID_AND_FULL_NAME
    pub fn conId(&self) -> String { format!("{}. {} {}", self.id, self.clase, self.nombre) }
}
pub trait Programa {
    fn objetos(&self) -> Vec<Objeto>;
    fn selecciona(&self, id: i64, si: bool);
    /// Ejecuta una orden con los valores de su formulario; `accion` si es del menú dinámico.
    fn ejecuta(&self, accion: bool, titulo: &str, funcion: &str, args: &[Stackel]) -> R<()>;
    /// OBJECT: el objeto mismo, para los editores.
    fn objeto(&self, _id: i64) -> Option<praat_interprete::Obj> { None }
    /// praat_new con el nombre que ya trae el objeto.
    fn publica(&self, _publicacion: Box<dyn praat_objetos::thing::Data>) -> R<()> { throw("No hay lista de objetos.") }
    /// DO_RunTheScriptFromAnyAddedMenuCommand
    fn guion(&self, ruta: &str) -> R<()>;
    /// Thing_classFromClassName: falla si la clase no existe.
    fn clase(&self, nombre: &str) -> R<()>;
    /// El dibujo sin ventana, que la de Praat Picture refleja.
    fn con_dibujo(&self, f: &mut dyn FnMut(&mut praat_graficos::Picture));
}
#[derive(Default)]
pub struct structPraat_Command {
    /// class1..class4, sin huecos, y cuántos objetos de cada una; 0 es cualquier número.
    pub clases: [Option<Rc<str>>; 4], pub n: [i64; 4],
    pub title: Option<String>,
    /// El nombre de la función; nulo en separadores y submenús.
    pub callback: Option<Rc<str>>,
    pub visible: bool, pub executable: bool, pub depth: i32, pub hidden: bool, pub toggled: bool, pub phase: i32, pub unhidable: bool, pub attractive: bool, pub noApi: bool, pub forceApi: bool, pub added: bool,
    pub deprecationYear: i32, pub button: Boton, pub window: Option<String>, pub menu: Option<String>, pub script: Option<String>, pub after: Option<String>,
    /// for sorting the added commands
    pub uniqueID: i64, pub sortingTail: usize,
}
pub type Praat_Command = Ref<structPraat_Command>;
/// En C++, un GuiThing al que se pregunta su clase.
#[derive(Clone, Copy, Default)]
pub enum Boton { #[default] Nada, Item(GuiMenuItem), Boton(GuiButton), Rotulo(GuiLabel) }
impl Boton {
    pub fn cosa(self) -> GuiThing { match self { Boton::Nada => nulo(), Boton::Item(x) => x.into(), Boton::Boton(x) => x.into(), Boton::Rotulo(x) => x.into() } }
}
impl structPraat_Command {
    pub fn titulo(&self) -> &str { self.title.as_deref().unwrap_or("") }
    /// Con la cruz de lo añadido por un guion.
    pub(crate) fn rotulo(&self) -> String { if self.added { format!("\u{207A}{}", self.titulo()) } else { self.titulo().into() } }
    pub(crate) fn esGuion(&self) -> bool { self.callback.as_deref() == Some(DO_RunTheScriptFromAnyAddedMenuCommand) }
}
thread_local! {
    pub(crate) static PHASE: Cell<i32> = const { Cell::new(0) };
    pub(crate) static BATCH: Cell<bool> = const { Cell::new(false) };
    pub(crate) static BACKGROUNDING: Cell<bool> = const { Cell::new(false) };
    pub(crate) static TOP_SHELL: Cell<GuiWindow> = const { Cell::new(nulo()) };
    static PROGRAMA: RefCell<Option<Rc<dyn Programa>>> = const { RefCell::new(None) };
}
pub fn praatP_phase() -> i32 { PHASE.get() }
pub fn topShell() -> GuiWindow { TOP_SHELL.get() }
pub fn batch() -> bool { BATCH.get() }
pub fn Melder_backgrounding() -> bool { BACKGROUNDING.get() }
pub fn pon_programa(p: Option<Rc<dyn Programa>>) { PROGRAMA.with(|x| *x.borrow_mut() = p) }
pub fn programa() -> Rc<dyn Programa> { PROGRAMA.with(|x| x.borrow().clone()).expect("falta pon_programa") }
/// Melder_relativePathToFile y MelderFile_peekPath
pub fn rutaCompleta(s: &str) -> String {
    let casa = || std::env::var("USERPROFILE").unwrap_or_default();
    if s == "~" { return casa(); }
    if let Some(r) = s.strip_prefix("~/").or(s.strip_prefix("~\\")) { return format!("{}\\{}", casa(), r.replace('/', "\\")); }
    let s = s.replace('/', "\\");
    if s.contains(':') || s.starts_with("\\\\") { return s; }
    let c = std::env::current_dir().unwrap_or_default().display().to_string();
    format!("{}{}{s}", c, if c.ends_with('\\') || s.starts_with('\\') { "" } else { "\\" })
}
/// str32cmp: por puntos de código.
pub(crate) fn compara(a: &Option<Rc<str>>, b: &Option<Rc<str>>) -> std::cmp::Ordering { a.as_deref().cmp(&b.as_deref()) }

/// Una línea de menus.txt con sus títulos alternativos: el primero se ve, los demás quedan ocultos.
pub(crate) fn alternativas(title: Option<&str>, mut flags: u32) -> Vec<(Option<String>, u32)> {
    let Some(t) = title.filter(|t| t.contains(" || ")) else { return vec![(title.map(Into::into), flags)] };
    if flags < 8 { flags *= GuiMenu_DEPTH(1) } // because the flags are ORed below
    t.split(" || ").enumerate().map(|(i, s)| (Some(s.to_string()), if i == 0 { flags } else { flags | GuiMenu_HIDDEN })).collect()
}
