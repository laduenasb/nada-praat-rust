// SPDX-License-Identifier: GPL-3.0-or-later
//! Data_Description (sys/Data.h, sys/Data.cpp y sys/oo_DESCRIPTION.h): los campos de cada clase, con su nombre, su tipo y dónde están; los enseña el inspector.
//! Copyright (C) 1992-2024 Paul Boersma. Traducido de Praat 7.0.04.
//! Una dirección (`void *`) es aquí un `Dir`, que recuerda qué tipo hay en ella. Los punteros valen mientras el objeto exista y no cambie de forma, como en el original.
use crate::thing::{Collection, CollectionOf, Data};
use praat_melder::{ftoa::atoi, tensor::Mat};
use std::rc::Rc;

pub const bytewa: i32 = 1; pub const int16wa: i32 = 2; pub const intwa: i32 = 3; pub const integerwa: i32 = 4; pub const ubytewa: i32 = 5; pub const uintwa: i32 = 6; pub const uintegerwa: i32 = 7;
pub const floatwa: i32 = 8; pub const doublewa: i32 = 9; pub const complexwa: i32 = 10; pub const enumwa: i32 = 11; pub const lenumwa: i32 = 12; pub const booleanwa: i32 = 13; pub const questionwa: i32 = 14;
pub const stringwa: i32 = 15; pub const lstringwa: i32 = 16; pub const maxsingletypewa: i32 = lstringwa;
pub const structwa: i32 = 17; pub const objectwa: i32 = 19; pub const collectionofwa: i32 = 20; pub const collectionwa: i32 = 21; pub const inheritwa: i32 = 22;

/// Las funciones _getText y _getValue de una enumeración.
#[derive(Clone, Copy)]
pub struct Enumerado { pub texto: fn(i32) -> &'static str, pub valor: fn(&str) -> i32 }
/// structData_Description. `tag`: la descripción de la estructura, de la clase del objeto o de la clase madre.
pub struct Miembro {
    pub name: &'static str, pub tipo: i32, pub rank: i32, pub tag: Option<fn() -> Option<Descr>>, pub enumerado: Option<Enumerado>, pub conjunto: Option<Enumerado>,
    pub max1: Option<&'static str>, pub max2: Option<&'static str>,
}
/// Data_Description: desde un miembro hasta el final de su lista.
pub type Descr = &'static [Miembro];

pub trait Estructura { fn describe(&self) -> Descr; fn miembro(&mut self, i: usize) -> Dir; }
pub trait Fila { fn elemento(&mut self, i: usize) -> Option<Dir>; }
pub trait Lista { fn cuantos(&self) -> usize; fn objeto(&mut self, i: usize) -> Option<*mut dyn Data>; }
#[derive(Clone, Copy)]
pub enum Dir {
    Nada, Fijo(i64), Byte(*mut i8), Int16(*mut i16), Int(*mut i32), Integer(*mut i64), Ubyte(*mut u8), Double(*mut f64), Complex(*mut (f64, f64)), Boolean(*mut bool), String(*mut Option<String>),
    Fila(*mut dyn Fila), Estructura(*mut dyn Estructura), Objeto(*mut dyn Data), Lista(*mut dyn Lista),
}
/// Lo que puede ser un campo.
pub trait Campo { fn dir(&mut self) -> Dir; }
macro_rules! campo { ($($t:ty => $v:ident),*) => { $(impl Campo for $t { fn dir(&mut self) -> Dir { Dir::$v(self) } })* } }
campo!(i8 => Byte, i16 => Int16, i32 => Int, i64 => Integer, u8 => Ubyte, f64 => Double, (f64, f64) => Complex, bool => Boolean, Option<String> => String);
impl<T: Campo + 'static> Fila for Vec<T> { fn elemento(&mut self, i: usize) -> Option<Dir> { self.get_mut(i).map(T::dir) } }
impl<T: Campo + 'static> Campo for Vec<T> { fn dir(&mut self) -> Dir { if self.is_empty() { Dir::Nada } else { Dir::Fila(self as *mut Self) } } }
impl<T: Campo + 'static> Campo for Mat<T> { fn dir(&mut self) -> Dir { self.cells.dir() } }
impl<T: Data> Campo for Option<Box<T>> { fn dir(&mut self) -> Dir { self.as_mut().map_or(Dir::Nada, |x| Dir::Objeto(&mut **x as *mut T)) } }
impl Campo for Option<Rc<dyn Data>> { fn dir(&mut self) -> Dir { self.as_ref().map_or(Dir::Nada, |x| Dir::Objeto(Rc::as_ptr(x).cast_mut())) } }
impl<T: Data> Lista for CollectionOf<T> { fn cuantos(&self) -> usize { self.at.len() } fn objeto(&mut self, i: usize) -> Option<*mut dyn Data> { self.at.get_mut(i).map(|x| x as *mut T as *mut dyn Data) } }
impl<T: Data> Campo for CollectionOf<T> { fn dir(&mut self) -> Dir { Dir::Lista(self as *mut Self) } }
impl Lista for Collection { fn cuantos(&self) -> usize { self.items.len() } fn objeto(&mut self, i: usize) -> Option<*mut dyn Data> { self.items.get_mut(i).map(|x| &mut **x as *mut dyn Data) } }

pub static COLECCION: [Miembro; 2] = [
    Miembro { name: "size", tipo: integerwa, rank: 0, tag: None, enumerado: None, conjunto: None, max1: None, max2: None },
    Miembro { name: "items", tipo: objectwa, rank: 1, tag: None, enumerado: None, conjunto: None, max1: Some("size"), max2: None },
];
fn de_lista(x: *mut dyn Lista, i: usize) -> Dir { let n = unsafe { (*x).cuantos() }; if i == 0 { Dir::Fijo(n as i64) } else if n == 0 { Dir::Nada } else { Dir::Lista(x) } }
impl Collection {
    pub fn v1_describe(&self) -> Option<Descr> { Some(&COLECCION) }
    pub fn v1_miembro(&mut self, _: Descr, i: usize) -> Dir { de_lista(self as *mut Self, i) }
}
impl Dir {
    pub fn nada(self) -> bool { matches!(self, Dir::Nada) }
    /// v_description del objeto, o la de la estructura.
    pub fn describe(self) -> Option<Descr> { unsafe { match self { Dir::Objeto(x) => (*x).describe(), Dir::Estructura(x) => Some((*x).describe()), Dir::Lista(_) => Some(&COLECCION), _ => None } } }
    /// La dirección del miembro `i` de la parte `d`.
    pub fn miembro(self, d: Descr, i: usize) -> Dir { unsafe { match self { Dir::Objeto(x) => (*x).miembro(d, i), Dir::Estructura(x) => (*x).miembro(i), Dir::Lista(x) => de_lista(x, i), _ => Dir::Nada } } }
    /// El elemento `i`, desde 0.
    pub fn elemento(self, i: i64) -> Option<Dir> {
        let i = usize::try_from(i).ok()?;
        unsafe { match self { Dir::Fila(x) => (*x).elemento(i), Dir::Lista(x) => (*x).objeto(i).map(Dir::Objeto), _ => None } }
    }
}
pub fn misma(a: Descr, b: Descr) -> bool { std::ptr::eq(a.as_ptr(), b.as_ptr()) }
/// La parte de la clase madre.
fn madre(d: Descr) -> Option<Descr> { let p = d.first()?; if p.tipo == inheritwa { (p.tag?)() } else { None } }
pub fn Data_Description_countMembers(d: Descr) -> i64 { d.len() as i64 + madre(d).map_or(0, Data_Description_countMembers) }
/// La parte y el puesto del miembro que se llama así.
pub fn Data_Description_findMatch(d: Descr, name: &str) -> Option<(Descr, usize)> { d.iter().position(|m| m.name == name).map(|i| (d, i)).or_else(|| Data_Description_findMatch(madre(d)?, name)) }
/// El primer miembro cuyo tamaño depende de `string`.
pub fn Data_Description_findNumberUse(d: Descr, string: &str) -> Option<&'static Miembro> { d.iter().find(|m| m.max1 == Some(string) || m.max2 == Some(string)).or_else(|| Data_Description_findNumberUse(madre(d)?, string)) }
pub fn Data_Description_integer(address: Dir) -> i64 {
    unsafe { match address {
        Dir::Fijo(x) => x, Dir::Byte(x) => *x as i64, Dir::Int16(x) => *x as i64, Dir::Int(x) => *x as i64, Dir::Integer(x) => *x, Dir::Ubyte(x) => *x as i64, Dir::Boolean(x) => *x as i64,
        Dir::Lista(x) => (*x).cuantos() as i64,
        Dir::Objeto(x) => match (*x).describe() { Some(d) if misma(d, &COLECCION) => Data_Description_integer((*x).miembro(d, 0)), _ => 0 },
        _ => 0,
    } }
}
/// Sin fórmula vale 1. Lo que no es el nombre de un miembro vale 0.
pub fn Data_Description_evaluateInteger(address: Dir, d: Descr, formula: Option<&str>) -> i64 {
    let Some(formula) = formula else { return 1 };
    if !formula.starts_with(|c: char| c.is_ascii_lowercase()) { return atoi(formula) as i64 }
    let (mut nombre, mut mas) = (formula, 0);
    if let Some(i) = nombre.find(" - 1") { nombre = &nombre[..i]; mas -= 1 }
    if let Some(i) = nombre.find(" + 1") { nombre = &nombre[..i]; mas += 1 }
    if let Some(i) = nombre.find(" -> size") { nombre = &nombre[..i] }
    Data_Description_findMatch(d, nombre).map_or(0, |(parte, i)| Data_Description_integer(address.miembro(parte, i)) + mas)
}
