// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Thing, sys/Data y sys/Collection. La herencia de C++ es aquí un campo `base` con Deref; los métodos virtuales, el trait `Data`.
#![allow(non_upper_case_globals, non_snake_case)]
use crate::data::class_from_name;
use praat_melder::{tensor::Mat, abcio::{BinIn, BinOut}, ftoa::atoi, readtext::MelderReadText, throw, writefile::TextOut, Context, R};
use std::any::Any;
use std::cell::RefCell;
use std::fmt::Debug;
use std::sync::atomic::{AtomicI64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { Collection, Ordered, Sorted, SortedSet, SortedSetOfInteger, SortedSetOfDouble, SortedSetOfString, SortedSetOfStringOf }
pub struct ClassInfo {
    pub name: &'static str,
    pub parent: Option<&'static ClassInfo>,
    pub version: i32,
    pub create: fn() -> Box<dyn Data>,
    pub collection: Option<Kind>,
}
impl ClassInfo {
    pub fn is_a(&'static self, ancestor: &ClassInfo) -> bool {
        let mut c = Some(self);
        while let Some(x) = c {
            if x.name == ancestor.name { return true; }
            c = x.parent;
        }
        false
    }
    pub fn name_and_version(&self) -> String { if self.version > 0 { format!("{} {}", self.name, self.version) } else { self.name.into() } }
}
pub trait Data: Any + Debug {
    fn class_info(&self) -> &'static ClassInfo;
    fn thing(&self) -> &Daata;
    fn thing_mut(&mut self) -> &mut Daata;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn data_copy(&self) -> Box<dyn Data>;
    fn dyn_equal(&self, thee: &dyn Data) -> bool;
    fn dyn_can_write_as_encoding(&self, encoding: u32) -> bool;
    fn dyn_write_text(&self, f: &mut TextOut) -> R<()>;
    fn dyn_read_text(&mut self, t: &mut MelderReadText, fv: i32) -> R<()>;
    fn dyn_write_binary(&self, f: &mut BinOut) -> R<()>;
    fn dyn_read_binary(&mut self, f: &mut BinIn, fv: i32) -> R<()>;
    fn v_repair(&mut self) {}
    /// v_description, y la dirección de uno de sus miembros.
    fn describe(&self) -> Option<crate::describe::Descr>;
    fn miembro(&mut self, d: crate::describe::Descr, i: usize) -> crate::describe::Dir;
}
/// Data_equal. (Praat ataja además cuando los bytes del objeto coinciden, lo que solo cambia el caso de los NaN en objetos sin punteros.)
pub fn data_equal(me: &dyn Data, thee: &dyn Data) -> bool { me.class_info().name == thee.class_info().name && me.dyn_equal(thee) }

/// Conecta los métodos v1_ de una clase con el trait y añade la copia (Data_copy, que conserva el nombre).
#[macro_export]
macro_rules! data_class {
    ($c:ident, $info:ident $(, $repair:path)?) => {
        impl Clone for $c {
            fn clone(&self) -> Self { let mut thee = Self::default(); self.v1_copy(&mut thee); $crate::thing::Data::thing_mut(&mut thee).name = $crate::thing::Data::thing(self).name.clone(); thee }
        }
        impl $crate::thing::Data for $c {
            fn class_info(&self) -> &'static $crate::thing::ClassInfo { &$info }
            fn thing(&self) -> &$crate::thing::Daata { self }
            fn thing_mut(&mut self) -> &mut $crate::thing::Daata { self }
            fn as_any(&self) -> &dyn std::any::Any { self }
            fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
            fn data_copy(&self) -> Box<dyn $crate::thing::Data> { Box::new(self.clone()) }
            fn dyn_equal(&self, thee: &dyn $crate::thing::Data) -> bool { thee.as_any().downcast_ref::<$c>().is_some_and(|x| self.v1_equal(x)) }
            fn dyn_can_write_as_encoding(&self, encoding: u32) -> bool { self.v1_can_write_as_encoding(encoding) }
            fn dyn_write_text(&self, f: &mut praat_melder::writefile::TextOut) -> praat_melder::R<()> { self.v1_write_text(f) }
            fn dyn_read_text(&mut self, t: &mut praat_melder::readtext::MelderReadText, fv: i32) -> praat_melder::R<()> { self.v1_read_text(t, fv, &$info) }
            fn dyn_write_binary(&self, f: &mut praat_melder::abcio::BinOut) -> praat_melder::R<()> { self.v1_write_binary(f) }
            fn dyn_read_binary(&mut self, f: &mut praat_melder::abcio::BinIn, fv: i32) -> praat_melder::R<()> { self.v1_read_binary(f, fv, &$info) }
            fn describe(&self) -> Option<$crate::describe::Descr> { self.v1_describe() }
            fn miembro(&mut self, d: $crate::describe::Descr, i: usize) -> $crate::describe::Dir { self.v1_miembro(d, i) }
            $(fn v_repair(&mut self) { $repair(self) })?
        }
    };
}
pub(crate) use data_class;

// sys/Thing.cpp: objetos vivos que tienen Daata como base.
static TOTAL_THINGS: AtomicI64 = AtomicI64::new(0);

pub fn total_things() -> i64 {
    TOTAL_THINGS.load(Ordering::SeqCst)
}

struct ThingLifetime;

impl Default for ThingLifetime {
    fn default() -> Self {
        TOTAL_THINGS.fetch_add(1, Ordering::SeqCst);
        Self
    }
}

impl Drop for ThingLifetime {
    fn drop(&mut self) {
        TOTAL_THINGS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// La raíz: Thing más Daata.
#[derive(Default)]
pub struct Daata {
    pub name: Option<String>,
    _lifetime: ThingLifetime,
}

impl Debug for Daata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Daata").field("name", &self.name).finish()
    }
}

pub static Daata_class: ClassInfo = ClassInfo { name: "Daata", parent: None, version: 0, create: || Box::new(Daata::default()), collection: None };
impl Daata {
    pub fn v1_describe(&self) -> Option<crate::describe::Descr> { None }
    pub fn v1_miembro(&mut self, _: crate::describe::Descr, _: usize) -> crate::describe::Dir { crate::describe::Dir::Nada }
    pub fn v1_copy(&self, _thee: &mut Daata) {}
    pub fn v1_equal(&self, _thee: &Daata) -> bool { true }   // los nombres pueden diferir
    pub fn v1_can_write_as_encoding(&self, _encoding: u32) -> bool { true }
    pub fn v1_write_text(&self, _f: &mut TextOut) -> R<()> { Ok(()) }
    pub fn v1_read_text(&mut self, _t: &mut MelderReadText, _fv: i32, _ci: &ClassInfo) -> R<()> { Ok(()) }
    pub fn v1_write_binary(&self, _f: &mut BinOut) -> R<()> { Ok(()) }
    pub fn v1_read_binary(&mut self, _f: &mut BinIn, _fv: i32, _ci: &ClassInfo) -> R<()> { Ok(()) }
}
data_class!(Daata, Daata_class);

/// Thing_messageNameAndAddress: para las trazas de depuración.
pub fn Thing_messageNameAndAddress(me: &dyn Data) -> String {
    let (clase, donde) = (me.class_info().name, praat_melder::ftoa::pointer(me.as_any() as *const dyn Any as *const u8));
    match &me.thing().name { Some(n) => format!("{clase}-{donde}-“{n}”"), None => format!("{clase}-{donde}") }
}

/// Thing_listReadableClasses: número y nombre de cada clase que se puede leer. Praat las recorre en el
/// orden de su tabla de dispersión y las numera según se registran; aquí, en el orden de READABLE.
pub fn Thing_listReadableClasses() -> String {
    crate::clases::READABLE.iter().enumerate().map(|(i, c)| format!("{}\t{}\n", i + 1, c.name)).collect()
}

pub fn read_text(me: &mut dyn Data, t: &mut MelderReadText, fv: i32) -> R<()> {
    me.dyn_read_text(t, fv).context(|| format!("{} not read.", me.class_info().name))?;
    me.v_repair();
    Ok(())
}
pub fn read_binary(me: &mut dyn Data, f: &mut BinIn, fv: i32) -> R<()> {
    me.dyn_read_binary(f, fv).context(|| format!("{} not read.", me.class_info().name))?;
    me.v_repair();
    Ok(())
}
/// Thing_newFromClassName: objeto y versión de formato («Pitch 1» → 1; sin número → 0).
pub fn new_from_class_name(name: &str) -> R<(Box<dyn Data>, i32)> {
    let short: String = name.chars().take(100).collect();
    let (class, version) = match short.split_once(' ') { Some((c, v)) => (c, atoi(v) as i32), None => (short.as_str(), 0) };
    match class_from_name(class) {
        Some(c) => Ok(((c.create)(), version)),
        None => throw(format!("Class “{class}” not recognized.\n{name} not created.")),
    }
}

#[derive(Default, Debug)]
pub struct Collection { pub base: Daata, pub items: Vec<Box<dyn Data>> }
impl std::ops::Deref for Collection { type Target = Daata; fn deref(&self) -> &Daata { &self.base } }
impl std::ops::DerefMut for Collection { fn deref_mut(&mut self) -> &mut Daata { &mut self.base } }
pub static Collection_class: ClassInfo = ClassInfo { name: "Collection", parent: Some(&Daata_class), version: 0, create: || Box::new(Collection::default()), collection: Some(Kind::Collection) };
fn name_of(me: &dyn Data) -> &Option<String> { &me.thing().name }

// Espacios que separan los campos de las cabeceras antiguas leídas con scanf.
fn collection_header_space(c: char) -> bool {
    c.is_ascii_whitespace() || c == '\x0b'
}

fn collection_header_word<'a>(header: &mut &'a str) -> &'a str {
    let rest = header.trim_start_matches(collection_header_space);
    let (word, tail) = rest.split_at(rest.find(collection_header_space).unwrap_or(rest.len()));
    *header = tail;
    word
}
impl Collection {
    pub fn v1_copy(&self, thee: &mut Collection) { thee.items = self.items.iter().map(|x| x.data_copy()).collect(); }
    pub fn v1_equal(&self, thee: &Collection) -> bool {
        self.items.len() == thee.items.len() && self.items.iter().zip(&thee.items).all(|(a, b)| data_equal(&**a, &**b))
    }
    pub fn v1_can_write_as_encoding(&self, encoding: u32) -> bool {
        self.items.iter().all(|x| encodable(name_of(&**x), encoding) && x.dyn_can_write_as_encoding(encoding))
    }
    pub fn v1_write_text(&self, f: &mut TextOut) -> R<()> {
        f.integer(self.items.len() as i64, &["size"]);
        f.intro(&["item []: ", if self.items.is_empty() { "(empty)" } else { "" }]);
        for (i, x) in self.items.iter().enumerate() {
            f.intro(&["item [", &(i + 1).to_string(), "]:"]);
            f.string(&Some(x.class_info().name_and_version()), &["class"]);
            f.string(name_of(&**x), &["name"]);
            x.dyn_write_text(f)?;
            f.exdent();
        }
        f.exdent();
        Ok(())
    }
    pub fn v1_read_text(&mut self, t: &mut MelderReadText, fv: i32, _ci: &ClassInfo) -> R<()> {
        if fv < 0 { return self.read_old_text(t); }
        for _ in 0..t.i32()? {
            let class = t.string()?.unwrap_or_default();
            let (mut x, version) = new_from_class_name(&class)?;
            x.thing_mut().name = t.string()?;
            read_text(&mut *x, t, version)?;
            self.items.push(x);
        }
        Ok(())
    }
    fn read_old_text(&mut self, t: &mut MelderReadText) -> R<()> {
        let size = t.read_line().and_then(|l| l.split_whitespace().next()?.parse::<i64>().ok()).filter(|n| *n >= 0);
        let Some(size) = size else { return throw("Collection::readText: cannot read size.") };
        for i in 1..=size {
            let line = loop {
                match t.read_line() {
                    None => return throw("Missing object line."),
                    Some(l) if l.starts_with("Object ") => break l,
                    _ => {}
                }
            };
            // sscanf "Object %td: class %199s %1999s%n"
            let header = &line["Object ".len()..];
            let parsed = header.split_once(':').and_then(|(number, rest)| {
                Some((number.trim_start_matches(collection_header_space).parse::<i64>().ok()?,
                      rest.trim_start_matches(collection_header_space).strip_prefix("class")?))
            });
            let Some((number, mut header)) = parsed else {
                return throw(format!("Collection::readText: cannot read header of object {i}."));
            };
            let class = collection_header_word(&mut header);
            if class.is_empty() { return throw(format!("Collection::readText: cannot read header of object {i}.")); }
            if number != i { return throw(format!("Collection::readText: read item number {number} while expecting {i}.")); }
            let tag = collection_header_word(&mut header);
            if !tag.is_empty() && tag != "name" { return throw(format!("Collection::readText: wrong header at object {i}.")); }
            let (mut x, _) = new_from_class_name(class)?;
            read_text(&mut *x, t, -1)?;
            if tag == "name" {
                x.thing_mut().name = Some(header.strip_prefix(' ').unwrap_or(header).into());
            }
            self.items.push(x);
        }
        Ok(())
    }
    pub fn v1_write_binary(&self, f: &mut BinOut) -> R<()> {
        f.i32(self.items.len() as i64);
        for x in &self.items {
            f.w8(&Some(x.class_info().name_and_version()));
            f.w16(name_of(&**x));
            x.dyn_write_binary(f)?;
        }
        Ok(())
    }
    pub fn v1_read_binary(&mut self, f: &mut BinIn, fv: i32, _ci: &ClassInfo) -> R<()> {
        let size = f.i32()?;
        if fv < 0 && size < 0 { return throw("Empty collection."); }
        for _ in 0..size {
            let x = if fv < 0 {
                let mut word = |limit: usize| -> R<String> {
                    let rest = &f.data[f.position..];
                    let Some(start) = rest.iter().position(|&b| !collection_header_space(char::from(b))) else {
                        return throw("Cannot read class and name.");
                    };
                    let len = rest[start..].iter().take(limit)
                        .take_while(|&&b| !collection_header_space(char::from(b))).count();
                    f.position += start + len;
                    Ok(String::from_utf8_lossy(&rest[start..start + len]).into_owned())
                };
                let (class, name) = (word(199)?, word(1999)?);
                let (mut x, _) = new_from_class_name(&class)?;
                if f.u8()? != 32 { return throw("Cannot read space."); }
                read_binary(&mut *x, f, -1)?;
                if name != "?" { x.thing_mut().name = Some(name); }
                x
            } else {
                let class = f.s8()?.unwrap_or_default();
                let (mut x, version) = new_from_class_name(&class)?;
                x.thing_mut().name = f.w16()?;
                read_binary(&mut *x, f, version)?;
                x
            };
            self.items.push(x);
        }
        Ok(())
    }
    /// addItem_move para las clases que lo usan al leer: al final (Ordered) o en orden y sin repetidos (SortedSetOfString).
    pub fn add_item(&mut self, kind: Kind, item: Box<dyn Data>) {
        let mut at = self.items.len();
        if kind == Kind::SortedSetOfString {
            let key = |x: &dyn Data| x.as_any().downcast_ref::<crate::clases::SimpleString>().and_then(|s| s.string.clone()).unwrap_or_default();
            let new = key(&*item);
            match self.items.binary_search_by(|x| key(&**x).cmp(&new)) { Ok(_) => return, Err(i) => at = i }
        } else {
            assert!(kind == Kind::Ordered, "orden de colección sin traducir: {kind:?}");
        }
        self.items.insert(at, item);
    }
}
data_class!(Collection, Collection_class);

macro_rules! collection_base {
    ($c:ident, $info:ident, $parent:ident, $parent_info:ident) => {
        #[derive(Default, Debug)]
        pub struct $c { pub base: $parent }
        impl std::ops::Deref for $c { type Target = $parent; fn deref(&self) -> &$parent { &self.base } }
        impl std::ops::DerefMut for $c { fn deref_mut(&mut self) -> &mut $parent { &mut self.base } }
        pub static $info: ClassInfo = ClassInfo { name: stringify!($c), parent: Some(&$parent_info), version: 0, create: || Box::new($c::default()), collection: Some(Kind::$c) };
        impl $c {
            pub fn v1_copy(&self, thee: &mut $c) { self.base.v1_copy(&mut thee.base); }
            pub fn v1_equal(&self, thee: &$c) -> bool { self.base.v1_equal(&thee.base) }
            pub fn v1_can_write_as_encoding(&self, encoding: u32) -> bool { self.base.v1_can_write_as_encoding(encoding) }
            pub fn v1_write_text(&self, f: &mut TextOut) -> R<()> { self.base.v1_write_text(f) }
            pub fn v1_read_text(&mut self, t: &mut MelderReadText, fv: i32, ci: &ClassInfo) -> R<()> { self.base.v1_read_text(t, fv, ci) }
            pub fn v1_write_binary(&self, f: &mut BinOut) -> R<()> { self.base.v1_write_binary(f) }
            pub fn v1_read_binary(&mut self, f: &mut BinIn, fv: i32, ci: &ClassInfo) -> R<()> { self.base.v1_read_binary(f, fv, ci) }
        }
        data_class!($c, $info);
    };
}
collection_base!(Ordered, Ordered_class, Collection, Collection_class);
collection_base!(Sorted, Sorted_class, Collection, Collection_class);
collection_base!(SortedSet, SortedSet_class, Sorted, Sorted_class);
collection_base!(SortedSetOfString, SortedSetOfString_class, SortedSet, SortedSet_class);

/// Colección con un solo tipo de elemento, dentro de un objeto (oo_COLLECTION_OF).
#[derive(Debug, Clone)]
pub struct CollectionOf<T> { pub at: Vec<T> }
impl<T> Default for CollectionOf<T> { fn default() -> Self { Self { at: Vec::new() } } }
impl<T: Data> CollectionOf<T> {
    pub fn equal(&self, thee: &Self) -> bool { self.at.len() == thee.at.len() && self.at.iter().zip(&thee.at).all(|(a, b)| data_equal(a, b)) }
    /// SortedSetOfDoubleOf::addItem_move: en orden; si la clave ya está, el elemento nuevo se descarta.
    pub fn add_to_sorted_set(&mut self, item: T, key: fn(&T) -> f64) {
        let k = key(&item);
        let i = self.at.partition_point(|x| key(x) <= k);
        if i > 0 && key(&self.at[i - 1]) == k { return; }
        self.at.insert(i, item);
    }
}

pub fn equal_objects<T: Data>(a: &Option<Box<T>>, b: &Option<Box<T>>) -> bool {
    match (a, b) { (None, None) => true, (Some(a), Some(b)) => data_equal(&**a, &**b), _ => false }
}
pub trait Strings_ { fn each(&self) -> Vec<&str>; }
impl Strings_ for Option<String> { fn each(&self) -> Vec<&str> { vec![self.as_deref().unwrap_or("")] } }
impl Strings_ for Vec<Option<String>> { fn each(&self) -> Vec<&str> { self.iter().map(|x| x.as_deref().unwrap_or("")).collect() } }
/// Un texto ausente equivale a uno vacío.
pub fn equal_vivo(a: &Option<std::rc::Rc<dyn Data>>, b: &Option<std::rc::Rc<dyn Data>>) -> bool {
    match (a, b) { (None, None) => true, (Some(a), Some(b)) => data_equal(&**a, &**b), _ => false }
}
/// NUMequal de vectores y matrices: dos valores indefinidos cuentan como iguales. (Los números sueltos se comparan con «!=», sin esto.)
pub trait Celdas { fn celdas(&self) -> (usize, &[f64]); }
impl Celdas for Vec<f64> { fn celdas(&self) -> (usize, &[f64]) { (1, self) } }
impl Celdas for Mat<f64> { fn celdas(&self) -> (usize, &[f64]) { (self.nrow, &self.cells) } }
pub fn equal_f64<C: Celdas>(a: &C, b: &C) -> bool {
    let ((n, a), (m, b)) = (a.celdas(), b.celdas());
    n == m && a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y || !x.is_finite() && !y.is_finite())
}
pub fn equal_strings<S: Strings_>(a: &S, b: &S) -> bool { a.each() == b.each() }
/// `encoding`: mayor código permitido (127 en ASCII, 255 en ISO Latin-1).
pub fn encodable<S: Strings_>(s: &S, encoding: u32) -> bool { s.each().iter().all(|x| x.chars().all(|c| c as u32 <= encoding)) }

pub fn check_version(fv: i32, ci: &ClassInfo) -> R<()> {
    if fv > ci.version { return throw("The format of this file is too new. Download a newer version of Praat."); }
    Ok(())
}
pub fn require(condition: bool, message: &str) -> R<()> { if condition { Ok(()) } else { throw(message) } }
/// Los Melder_assert de tamaño de los métodos de escritura.
pub fn check(condition: bool, field: &str) -> R<()> { if condition { Ok(()) } else { throw(format!("Assertion failed: size of {field}.")) } }
pub fn dim<T: Into<i64>>(n: T) -> usize { n.into().max(0) as usize }
/// Paso de lectura todavía sin traducir (ver PENDIENTE.md): error claro en vez de un resultado incompleto.
pub fn pending<T>(what: &str) -> R<T> { throw(format!("Pendiente de traducir: {what}.")) }

thread_local! {
    static DIRECTORY: RefCell<std::path::PathBuf> = RefCell::default();
    static NOTES: RefCell<Vec<String>> = RefCell::default();
}
pub fn set_directory_being_read(p: &std::path::Path) { DIRECTORY.with(|d| *d.borrow_mut() = p.into()); }
pub fn directory_being_read() -> std::path::PathBuf { DIRECTORY.with(|d| d.borrow().clone()) }
/// Paso sin traducir que no cambia los datos leídos de un archivo correcto; quien lee puede consultarlo con `take_notes`.
pub fn note_pending(what: &str) { NOTES.with(|n| n.borrow_mut().push(what.into())); }
pub fn take_notes() -> Vec<String> { NOTES.with(|n| std::mem::take(&mut *n.borrow_mut())) }

#[cfg(test)]
mod tests_de_nombres {
    use super::*;
    #[test]
    fn nombre_con_direccion_y_lista_de_clases() {
        let mut x = Daata::default();
        let sin = Thing_messageNameAndAddress(&x);
        assert!(sin.starts_with("Daata-") && sin.len() == "Daata-".len() + 16, "{sin}");
        x.name = Some("n".into());
        assert!(Thing_messageNameAndAddress(&x).ends_with("-“n”"));
        let l = Thing_listReadableClasses();
        assert_eq!(l.lines().count(), crate::clases::READABLE.len());
        assert!(l.starts_with("1\t"));
    }
}
