// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que en C++ dan las clases y las macros de sys/Preferences.h: métodos virtuales y preferencias de clase y de instancia.
//! Copyright (C) 1992-2026 Paul Boersma.
//!
//! Cada clase es una constante (`cSoundEditor`) con los métodos que redefine; los demás los pide a su madre.
use crate::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// Un puntero de C++: el `Ref` de praat-ventanas, propio de este crate para poder decir quién es hija de quién.
pub struct Yo<T>(*mut T);
impl<T> Copy for Yo<T> {}
impl<T> Clone for Yo<T> { fn clone(&self) -> Self { *self } }
impl<T> PartialEq for Yo<T> { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
impl<T> Default for Yo<T> { fn default() -> Self { Yo(std::ptr::null_mut()) } }
impl<T> Yo<T> {
    pub const NULO: Self = Yo(std::ptr::null_mut());
    pub fn nuevo(x: T) -> Self { Yo(Box::into_raw(Box::new(x))) }
    pub fn de(p: *mut T) -> Self { Yo(p) }
    pub fn nulo(self) -> bool { self.0.is_null() }
    /// La dirección, que lo distingue de los demás.
    pub fn dir(self) -> usize { self.0 as usize }
    pub fn si(self) -> bool { !self.0.is_null() }
    /// static_cast a una clase hija: solo vale si el objeto lo es de verdad.
    pub fn como<U>(self) -> Yo<U> { Yo(self.0.cast()) }
}
impl<T> std::ops::Deref for Yo<T> { type Target = T; #[track_caller] fn deref(&self) -> &T { assert!(!self.0.is_null(), "puntero nulo"); unsafe { &*self.0 } } }
impl<T> std::ops::DerefMut for Yo<T> { #[track_caller] fn deref_mut(&mut self) -> &mut T { assert!(!self.0.is_null(), "puntero nulo"); unsafe { &mut *self.0 } } }

/// autoXxx: un objeto propio, que puede faltar.
pub struct Auto<T>(Option<Box<T>>);
impl<T> Default for Auto<T> { fn default() -> Self { Auto(None) } }
impl<T> Auto<T> {
    pub fn si(&self) -> bool { self.0.is_some() }
    pub fn nulo(&self) -> bool { self.0.is_none() }
    pub fn reset(&mut self) { self.0 = None }
    pub fn get(&self) -> Yo<T> { self.0.as_ref().map_or(Yo::default(), |x| Yo((&**x as *const T).cast_mut())) }
    pub fn saca(self) -> T { *self.0.expect("objeto nulo") }
}
impl<T> From<T> for Auto<T> { fn from(x: T) -> Self { Auto(Some(Box::new(x))) } }
impl<T> std::ops::Deref for Auto<T> { type Target = T; #[track_caller] fn deref(&self) -> &T { self.0.as_ref().expect("objeto nulo") } }
impl<T> std::ops::DerefMut for Auto<T> { #[track_caller] fn deref_mut(&mut self) -> &mut T { self.0.as_mut().expect("objeto nulo") } }

/// Daata: el objeto que se edita, que es del programa. Puede faltar.
#[derive(Clone, Copy, Default)]
pub struct Daata(Option<*mut dyn Data>);
impl Daata {
    pub fn de(x: &mut dyn Data) -> Self { Daata(Some(unsafe { std::mem::transmute::<*mut (dyn Data + '_), *mut (dyn Data + 'static)>(x) })) }
    pub fn de_obj(o: &Obj) -> Self { Daata(Some(unsafe { &mut **o.as_ptr() })) }
    pub fn si(self) -> bool { self.0.is_some() }
    pub fn nulo(self) -> bool { self.0.is_none() }
    /// static_cast: nulo si no hay objeto, y fallo si es de otra clase.
    #[track_caller]
    pub fn como<T: 'static>(self) -> Yo<T> { match self.0 { None => Yo::default(), Some(p) => Yo(unsafe { &mut *p }.as_any_mut().downcast_mut::<T>().expect("un objeto de otra clase")) } }
    /// static_cast a una clase madre del objeto: vale para ella y para sus hijas. Nulo si no es ninguna.
    pub fn hijo<T: praat_ordenes::clases::Clase>(self) -> Yo<T> { self.0.and_then(|p| T::de_mut(unsafe { &mut *p })).map_or(Yo::default(), |x| Yo(x)) }
    pub fn es<T: 'static>(self) -> bool { self.0.is_some_and(|p| unsafe { &*p }.as_any().is::<T>()) }
    pub fn name(self) -> String { self.thing().name.clone().unwrap_or_default() }
}
impl PartialEq for Daata { fn eq(&self, o: &Self) -> bool { match (self.0, o.0) { (Some(a), Some(b)) => a.cast::<u8>() == b.cast::<u8>(), (None, None) => true, _ => false } } }
impl std::ops::Deref for Daata { type Target = dyn Data; #[track_caller] fn deref(&self) -> &(dyn Data + 'static) { unsafe { &*self.0.expect("dato nulo") } } }
impl std::ops::DerefMut for Daata { #[track_caller] fn deref_mut(&mut self) -> &mut (dyn Data + 'static) { unsafe { &mut *self.0.expect("dato nulo") } } }

/// Una clase de editor: el primer campo es la clase madre, así que un puntero vale también para ella.
#[macro_export]
macro_rules! editor {
    ($(#[$m:meta])* $s:ident as $r:ident : $madre:ident => $($abuela:ident),* ; { $($(#[$c:meta])* $f:ident : $t:ty = $v:expr),* $(,)? }) => {
        $(#[$m])* #[repr(C)] pub struct $s { pub madre: $madre, $($(#[$c])* pub $f: $t),* }
        impl Default for $s { fn default() -> Self { $s { madre: Default::default(), $($f: $v),* } } }
        impl std::ops::Deref for $s { type Target = $madre; fn deref(&self) -> &$madre { &self.madre } }
        impl std::ops::DerefMut for $s { fn deref_mut(&mut self) -> &mut $madre { &mut self.madre } }
        pub type $r = $crate::Yo<$s>;
        $(impl From<$crate::Yo<$s>> for $crate::Yo<$abuela> { fn from(x: $crate::Yo<$s>) -> Self { x.como() } })*
    };
}
/// Una orden de menú, con el objeto de su clase.
#[macro_export]
macro_rules! cb { ($f:expr) => { Some((|d, c, e| $f(d.como(), c, e)) as $crate::Orden) } }

macro_rules! virtuales { ($($(#[$m:meta])* $n:ident ( $($a:ident : $t:ty),* ) $(-> $r:ty)? ;)*) => {
    pub trait Clase: Sync + 'static {
        fn nombre(&self) -> &'static str;
        fn madre(&self) -> &'static dyn Clase;
        $($(#[$m])* fn $n(&self, me: DataGui $(, $a: $t)*) $(-> $r)? { self.madre().$n(me $(, $a)*) })*
    }
    /// Llamar a un método virtual: `me.v_draw()`.
    pub trait Virtuales: Into<DataGui> + Copy { $(#[inline] fn $n(self $(, $a: $t)*) $(-> $r)? { let d: DataGui = self.into(); d.classInfo.$n(d $(, $a)*) })* }
} }
virtuales! {
    // Thing y DataGui
    v1_info();
    v9_destroy();
    v9_repairPreferences();
    v_nameChanged();
    v_createMenuItems_prefs(menu: EditorMenu);
    v_createMenuItems_save(menu: EditorMenu);
    v_createMenuItems_edit(menu: EditorMenu);
    v_createMenuItems_play(menu: EditorMenu);
    v_createMenuItems_help(menu: EditorMenu);
    v_createMenus();
    v_updateMenuItems();
    v_prefs_addFields(cmd: EditorCommand) -> R<()>;
    v_prefs_setValues(cmd: EditorCommand);
    v_prefs_getValues(cmd: EditorCommand, v: &Valores) -> R<()>;
    v_form_pictureWindow(cmd: EditorCommand) -> R<()>;
    v_ok_pictureWindow(cmd: EditorCommand);
    v_do_pictureWindow(cmd: EditorCommand, v: &Valores);
    v_form_pictureMargins(cmd: EditorCommand) -> R<()>;
    v_ok_pictureMargins(cmd: EditorCommand);
    v_do_pictureMargins(cmd: EditorCommand, v: &Valores);
    // Editor
    v_dataToSaveForUndo() -> Option<Box<dyn Data>>;
    v_restoreDataFromUndo(savedData: &mut Box<dyn Data>);
    v_goAway();
    v_canFullScreen() -> bool;
    v_scriptable() -> bool;
    v_hasMenuBar() -> bool;
    v_canReportSettings() -> bool;
    v_hasEditMenu() -> bool;
    v_hasPlayMenu() -> bool;
    v_hasHelpMenu() -> bool;
    v_createChildren();
    v1_dataChanged(sender: Editor);
    // TextEditor
    v_fileBased() -> bool;
    v_extension() -> &'static str;
    v_clear();
    // HyperPage
    v_getNumberOfPages() -> i64;
    v_getCurrentPageNumber() -> i64;
    v_goToPage(title: Option<&str>) -> R<i32>;
    v_goToPage_number(goToPageNumber: i64) -> R<()>;
    v_defaultHeaders(cmd: EditorCommand);
    v_hasHistory() -> bool;
    v_isOrdered() -> bool;
    // TableEditor
    v_clickCell(row: i64, column: i64, shiftKeyPressed: bool) -> R<bool>;
    // FunctionEditor
    v_distributeAreas();
    v_draw();
    v_windowChanged();
    v_hasSelectionViewer() -> bool;
    v_drawSelectionViewer();
    v_drawRealTimeSelectionViewer(time: f64);
    v_domainName() -> &'static str;
    v_selectionViewerName() -> &'static str;
    v_format_domain() -> &'static str;
    v_format_short() -> &'static str;
    v_format_long() -> &'static str;
    v_format_units_long() -> &'static str;
    v_format_units_short() -> &'static str;
    v_format_totalDuration() -> &'static str;
    v_format_window() -> &'static str;
    v_format_selection() -> &'static str;
    v_fixedPrecision_long() -> i64;
    v_hasText() -> bool;
    v_play(startTime: f64, endTime: f64) -> R<()>;
    v_mouseInWideDataView(event: &GuiDrawingArea_MouseEvent, x_world: f64, globalY_fraction: f64) -> R<bool>;
    v_clickSelectionViewer(x_fraction: f64, y_fraction: f64);
    v_playCallback(phase: i32, startTime: f64, endTime: f64, currentTime: f64) -> i32;
    v_updateText();
    v_drawLegends();
    // FunctionArea
    v_invalidateAllDerivedDataCaches();
    v_computeAuxiliaryData();
    v_specializedHighlightBackground();
    v_drawInside();
    v_form_pictureSelection(cmd: EditorCommand) -> R<()>;
    v_ok_pictureSelection(cmd: EditorCommand);
    v_do_pictureSelection(cmd: EditorCommand, v: &Valores);
    v_mouse(event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool>;
    maximumInitialLengthOfWindow() -> f64;
    // RealTierArea
    v_minimumLegalY() -> f64;
    v_maximumLegalY() -> f64;
    v_updateScaling();
    v_hasSourceMenu() -> bool;
    v_rightTickUnits() -> &'static str;
    v_menuTitle() -> &'static str;
    v_quantityText() -> &'static str;
    v_setRangeTitle() -> &'static str;
    v_minimumLabelText() -> &'static str;
    v_maximumLabelText() -> &'static str;
    // SoundArea y SoundAnalysisArea
    v_getChannelName(channelNumber: i64) -> Option<String>;
    v_draw_analysis();
    v_draw_analysis_pulses();
    v_draw_analysis_formants();
    v_hasSpectrogram() -> bool;
    v_hasPitch() -> bool;
    v_hasIntensity() -> bool;
    v_hasFormants() -> bool;
    v_hasPulses() -> bool;
    v_reset_analysis();
    v_createMenuItems_formant(menu: EditorMenu);
    v_spectrogramInfo();
    v_pitchInfo();
    v_intensityInfo();
    v_formantsInfo();
    v_pulsesInfo();
}
impl<T> Virtuales for Yo<T> where Yo<T>: Into<DataGui> {}
/// Thing_isa
pub fn Thing_isa(me: impl Into<DataGui>, nombre: &str) -> bool {
    let mut c: &dyn Clase = me.into().classInfo;
    loop { if c.nombre() == nombre { return true; } if c.nombre() == "DataGui" { return false; } c = c.madre(); }
}
pub fn Thing_className(me: impl Into<DataGui>) -> &'static str { me.into().classInfo.nombre() }

// ---- Preferencias ----

#[derive(Clone, PartialEq, Debug)]
pub enum Pref { Bool(bool), Int(i64), Real(f64), Enum(i32), Texto(String) }
impl From<bool> for Pref { fn from(x: bool) -> Self { Pref::Bool(x) } }
impl From<i64> for Pref { fn from(x: i64) -> Self { Pref::Int(x) } }
impl From<f64> for Pref { fn from(x: f64) -> Self { Pref::Real(x) } }
impl From<i32> for Pref { fn from(x: i32) -> Self { Pref::Enum(x) } }
impl From<&str> for Pref { fn from(x: &str) -> Self { Pref::Texto(x.into()) } }
impl From<String> for Pref { fn from(x: String) -> Self { Pref::Texto(x) } }
/// Una línea de prefs.txt: clase, de instancia o de clase, añadida o redefinida, nombre, tipo, versión y valor de fábrica.
struct Decl { instancia: bool, nueva: bool, defecto: &'static str, valor: Pref }
type Clave = (&'static str, &'static str);
thread_local! {
    static DECL: HashMap<&'static str, HashMap<&'static str, Decl>> = { let mut m: HashMap<&'static str, HashMap<&'static str, Decl>> = HashMap::new(); for l in include_str!("prefs.txt").lines() {
        let c: Vec<&'static str> = l.split('\t').collect();
        let n = praat_melder::ftoa::atof(c[6]);
        let valor = match c[4] { "Bool" => Pref::Bool(c[6] == "1"), "Int" | "Integer" => Pref::Int(n as i64), "Double" => Pref::Real(n), "Enum" => Pref::Enum(n as i32), _ => Pref::Texto(c[6].into()) };
        m.entry(c[0]).or_default().insert(c[3], Decl { instancia: c[1] == "I", nueva: c[2] == "a", defecto: c[6], valor });
    } m };
    static VALORES: RefCell<HashMap<Clave, Pref>> = RefCell::default();
}
/// La clase más cercana que declara la preferencia.
fn declara(me: DataGui, nombre: &str) -> Clave {
    let mut c: &dyn Clase = me.classInfo;
    loop {
        if let Some(k) = DECL.with(|d| Some((c.nombre(), *d.get(c.nombre())?.get_key_value(nombre)?.0))) { return k; }
        assert!(c.nombre() != "DataGui", "{} no tiene la preferencia {nombre}", Thing_className(me));
        c = c.madre();
    }
}
fn de_clase(k: Clave) -> Pref { VALORES.with(|v| v.borrow().get(&k).cloned()).unwrap_or_else(|| DECL.with(|d| d[k.0][k.1].valor.clone())) }
fn mismoTipo(a: &Pref, b: &Pref, n: &str) { assert!(std::mem::discriminant(a) == std::mem::discriminant(b), "preferencia {n}: {a:?} y {b:?}") }
/// v1_copyPreferencesToInstance
pub(crate) fn copyPreferencesToInstance(mut me: DataGui) {
    let mut c: &dyn Clase = me.classInfo;
    let mut nombres = vec![];
    loop {
        DECL.with(|d| nombres.extend(d.get(c.nombre()).into_iter().flatten().filter(|x| x.1.instancia && x.1.nueva).map(|x| *x.0)));
        if c.nombre() == "DataGui" { break; }
        c = c.madre();
    }
    for n in nombres { let v = de_clase(declara(me, n)); me.instancePrefs.insert(n, v); }
}
/// `i` de instancia, `c` de clase y `d` de fábrica: `me.iR("scaling_height")` es `my instancePref_scaling_height()`.
pub trait Preferencias: Into<DataGui> + Copy {
    fn instancePref(self, n: &str) -> Pref { let d: DataGui = self.into(); d.instancePrefs.get(n).unwrap_or_else(|| panic!("{} no tiene la preferencia {n}", Thing_className(d))).clone() }
    fn classPref(self, n: &str) -> Pref { de_clase(declara(self.into(), n)) }
    /// También cambia la de la clase, para las ventanas que se abran después.
    fn setInstancePref(self, n: &str, x: impl Into<Pref>) {
        let mut d: DataGui = self.into();
        let (x, k) = (x.into(), declara(d, n));
        mismoTipo(&x, &de_clase(k), n);
        *d.instancePrefs.get_mut(n).expect("preferencia de instancia") = x.clone();
        VALORES.with(|v| v.borrow_mut().insert(k, x));
    }
    fn setClassPref(self, n: &str, x: impl Into<Pref>) {
        let (x, k) = (x.into(), declara(self.into(), n));
        mismoTipo(&x, &de_clase(k), n);
        VALORES.with(|v| v.borrow_mut().insert(k, x));
    }
    fn iB(self, n: &str) -> bool { match self.instancePref(n) { Pref::Bool(x) => x, x => panic!("{n}: {x:?}") } }
    fn iI(self, n: &str) -> i64 { match self.instancePref(n) { Pref::Int(x) => x, x => panic!("{n}: {x:?}") } }
    fn iR(self, n: &str) -> f64 { match self.instancePref(n) { Pref::Real(x) => x, x => panic!("{n}: {x:?}") } }
    fn iE(self, n: &str) -> i32 { match self.instancePref(n) { Pref::Enum(x) => x, x => panic!("{n}: {x:?}") } }
    fn iS(self, n: &str) -> String { match self.instancePref(n) { Pref::Texto(x) => x, x => panic!("{n}: {x:?}") } }
    fn cB(self, n: &str) -> bool { match self.classPref(n) { Pref::Bool(x) => x, x => panic!("{n}: {x:?}") } }
    fn cI(self, n: &str) -> i64 { match self.classPref(n) { Pref::Int(x) => x, x => panic!("{n}: {x:?}") } }
    fn cR(self, n: &str) -> f64 { match self.classPref(n) { Pref::Real(x) => x, x => panic!("{n}: {x:?}") } }
    fn cE(self, n: &str) -> i32 { match self.classPref(n) { Pref::Enum(x) => x, x => panic!("{n}: {x:?}") } }
    fn cS(self, n: &str) -> String { match self.classPref(n) { Pref::Texto(x) => x, x => panic!("{n}: {x:?}") } }
    fn dS(self, n: &str) -> &'static str { let k = declara(self.into(), n); DECL.with(|d| d[k.0][k.1].defecto) }
    fn dB(self, n: &str) -> bool { self.dS(n) == "1" }
    fn dE(self, n: &str) -> i32 { let k = declara(self.into(), n); match DECL.with(|d| d[k.0][k.1].valor.clone()) { Pref::Enum(x) => x, x => panic!("{n}: {x:?}") } }
}
impl<T> Preferencias for Yo<T> where Yo<T>: Into<DataGui> {}
