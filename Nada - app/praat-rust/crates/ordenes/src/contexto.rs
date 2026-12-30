// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que recibe cada orden y las macros que imitan a las de sys/praatM.h (QUERY_ONE_FOR_REAL, MODIFY_EACH, CONVERT_EACH_TO_ONE…).
use crate::{anfitrion::Ventana, clases::Clase, registro::Funcion, ui::Args};
use crate::comun::{apunta_clase, apunta_nombre};
use praat_interprete::{interprete::ReturnType, Obj, Praat};
use praat_melder::{ftoa::double, R};
use praat_objetos::thing::Data;
use std::cell::{Ref, RefMut};

pub struct Ctx<'a> { pub p: &'a mut Praat, pub h: &'a Ventana, pub a: Args, pub f: &'static Funcion, pub titulo: &'a str }
/// El objeto visto como su clase.
/// También las clases madre: las funciones de praat-algoritmos pueden recibir una de ellas.
fn madres(x: &dyn Data) { let i = x.class_info(); let mut m = i.parent; while let Some(y) = m { if !matches!(y.name, "Thing" | "Daata" | "Function" | "Sampled" | "SampledXY") { apunta_nombre(y.name, &x.thing().name, i.name) } m = y.parent } }
pub fn ver<T: Clase>(o: &Obj) -> Ref<'_, T> { Ref::map(o.borrow(), |x| { let y = T::de(&**x).expect("objeto de otra clase"); let c = x.class_info().name; madres(&**x); if c != T::NOMBRE { apunta_clase(y, c) } y }) }
pub fn cambia<T: Clase>(o: &Obj) -> RefMut<'_, T> { RefMut::map(o.borrow_mut(), |x| { let c = x.class_info().name; madres(&**x); let y = T::de_mut(&mut **x).expect("objeto de otra clase"); if c != T::NOMBRE { apunta_clase(y, c) } y }) }

impl Ctx<'_> {
    /// Aviso al primer objeto de una modificación, consulta o conversión.
    /// Las órdenes débiles también avisan si hubo un error.
    pub fn modifica_primero(&mut self, primero: &Obj, modifica: impl FnOnce(&mut Self) -> R<()>) -> R<()> {
        let resultado = modifica(self);
        let modelo = &self.f.modelo;
        let debil = modelo.starts_with("MODIFY_FIRST_OF_ONE_WEAK")
            || modelo.starts_with("QUERY_ONE_WEAK")
            || modelo.starts_with("CONVERT_ONE_WEAK");
        if resultado.is_ok() || debil {
            crate::a_mano::avisa_cambio(self, primero);
        }
        resultado
    }
    /// LOOP: los seleccionados de una clase (o de sus hijas), con su nombre.
    pub fn todos<T: Clase>(&self) -> Vec<(Obj, String)> { self.h.seleccion().into_iter().filter(|x| T::de(&**x.1.borrow()).is_some()).map(|x| (x.1, x.2)).collect() }
    /// Aviso después de modificar o convertir cada objeto seleccionado.
    pub fn modifica_cada<T: Clase>(&mut self, mut modifica: impl FnMut(&mut Self, &Obj) -> R<()>) -> R<()> {
        let debil = self.f.modelo.starts_with("MODIFY_EACH_WEAK")
            || self.f.modelo.starts_with("CONVERT_EACH_WEAK");
        let objetos: Vec<_> = self.h.seleccion().into_iter()
            .filter(|(_, o, _)| T::de(&**o.borrow()).is_some())
            .map(|(i, o, _)| (self.h.id_y_archivo(i).0, o))
            .collect();
        for (id, o) in objetos {
            let resultado = modifica(self, &o);
            if debil || resultado.is_ok() {
                if let Some(avisa) = self.h.datos_cambiados.get() {
                    avisa(id);
                }
            }
            resultado?;
        }
        Ok(())
    }
    /// FIND_ONE: el primero.
    pub fn uno<T: Clase>(&self) -> (Obj, String) { self.todos::<T>().into_iter().next().unwrap_or_else(|| panic!("{}: no hay {} seleccionado", self.f.nombre, T::NOMBRE)) }
    pub fn dos<T: Clase>(&self) -> ((Obj, String), (Obj, String)) { let mut v = self.todos::<T>().into_iter(); (v.next().expect("faltan objetos"), v.next().expect("faltan objetos")) }
    pub fn devuelve(&self, t: ReturnType) { self.p.interprete().borrow_mut().returnType = t; }
    /// Melder_information
    pub fn informa(&mut self, s: &str) { self.devuelve(ReturnType::STRING_); self.p.Melder_information(s); }
    pub fn real(&mut self, x: f64, detras: &str) { self.devuelve(ReturnType::REAL_); self.p.Melder_information(&(double(x) + detras)); }
    pub fn entero(&mut self, x: i64, detras: &str) { self.devuelve(ReturnType::INTEGER_); self.p.Melder_information(&(double(x as f64) + detras)); }
    /// BOOLEAN_: un guion no puede asignarlo («unknown return type»), como en Praat.
    pub fn logico(&mut self, x: f64, detras: &str) { self.devuelve(if self.f.modelo.contains("FOR_BOOLEAN") { ReturnType::BOOLEAN_ } else { ReturnType::REAL_ }); self.p.Melder_information(&(double(x) + detras)); }
    /// El n-ésimo seleccionado (desde 0) de una clase exacta (CLASS == class…); si no hay, uno de una hija.
    pub fn n_esimo<T: Clase>(&self, n: usize) -> (Obj, String) {
        let v = self.todos::<T>();
        let e: Vec<_> = v.iter().filter(|x| x.0.borrow().class_info().name == T::NOMBRE).cloned().collect();
        if e.len() > n { e[n].clone() } else { v.get(n).unwrap_or_else(|| panic!("{}: falta {}", self.f.nombre, T::NOMBRE)).clone() }
    }
    /// praat_new: la orden devuelve un objeto.
    pub fn nuevo<T: Data>(&mut self, x: T, nombre: &str) -> R<()> { self.nuevo_caja(Box::new(x), nombre) }
    pub fn nuevo_caja(&mut self, x: Box<dyn Data>, nombre: &str) -> R<()> { self.h.nuevo(x, None, nombre)?; self.devuelve(ReturnType::OBJECT_); Ok(()) }
    pub fn matriz(&mut self, m: praat_numeros::MAT) { let i = self.p.interprete(); let mut i = i.borrow_mut(); i.returnType = ReturnType::REALMATRIX_; i.returnedRealMatrix = m.into(); }
    pub fn textos(&mut self, m: impl ATextos) { let m = m.a_textos(); let i = self.p.interprete(); let mut i = i.borrow_mut(); i.returnType = ReturnType::STRINGARRAY_; i.returnedStringArray = m.into(); }
    pub fn vector(&mut self, v: Vec<f64>) { let i = self.p.interprete(); let mut i = i.borrow_mut(); i.returnType = ReturnType::REALVECTOR_; i.returnedRealVector = v.into(); }
}

/// QUERY_ONE_FOR_REAL: `real!(t, "función", Clase, |me, a| valor, " unidad")`.
#[macro_export]
macro_rules! real { ($t:expr, $n:literal, $k:ty, |$me:ident, $a:ident| $e:expr, $u:expr) => { $t.insert($n, |c| { let o = c.uno::<$k>().0; let x: f64 = { let $me = &*$crate::contexto::ver::<$k>(&o); let $a = &c.a; let _ = $a; $e }; c.real(x, $u); Ok(()) }); } }
#[macro_export]
macro_rules! entero { ($t:expr, $n:literal, $k:ty, |$me:ident, $a:ident| $e:expr, $u:expr) => { $t.insert($n, |c| { let o = c.uno::<$k>().0; let x: i64 = { let $me = &*$crate::contexto::ver::<$k>(&o); let $a = &c.a; let _ = $a; $e }; c.entero(x, $u); Ok(()) }); } }
#[macro_export]
macro_rules! texto { ($t:expr, $n:literal, $k:ty, |$me:ident, $a:ident| $e:expr) => { $t.insert($n, |c| { let o = c.uno::<$k>().0; let x: String = { let $me = &*$crate::contexto::ver::<$k>(&o); let $a = &c.a; let _ = $a; $e.into() }; c.informa(&x); Ok(()) }); } }
/// QUERY_ONE_AND_ONE_FOR_REAL
#[macro_export]
macro_rules! real2 { ($t:expr, $n:literal, $k:ty, $q:ty, |$me:ident, $you:ident, $a:ident| $e:expr, $u:expr) => { $t.insert($n, |c| { let (o, q) = (c.uno::<$k>().0, c.uno::<$q>().0); let x: f64 = { let $me = &*$crate::contexto::ver::<$k>(&o); let $you = &*$crate::contexto::ver::<$q>(&q); let $a = &c.a; let _ = $a; $e }; c.real(x, $u); Ok(()) }); } }
/// QUERY_ONE_FOR_REAL_VECTOR
#[macro_export]
macro_rules! vector { ($t:expr, $n:literal, $k:ty, |$me:ident, $a:ident| $e:expr) => { $t.insert($n, |c| { let o = c.uno::<$k>().0; let x: Vec<f64> = { let $me = &*$crate::contexto::ver::<$k>(&o); let $a = &c.a; let _ = $a; $e }; c.vector(x); Ok(()) }); } }
/// MODIFY_EACH / MODIFY_EACH_WEAK, según el registro de la orden.
#[macro_export]
macro_rules! modifica {
    ($t:expr, $n:literal, $k:ty, |$me:ident, $a:ident| $e:expr) => {
        $t.insert($n, |c| {
            c.modifica_cada::<$k>(|c, o| {
                let $me = &mut *$crate::contexto::cambia::<$k>(o);
                let $a = &c.a;
                let _ = $a;
                $e;
                Ok(())
            })
        });
    }
}
/// CONVERT_EACH_TO_ONE: el objeto nuevo y su nombre (`n` es el del viejo).
#[macro_export]
macro_rules! convierte { ($t:expr, $n:literal, $k:ty, |$me:ident, $a:ident, $m:ident| $e:expr) => { $t.insert($n, |c| { for (o, nombre) in c.todos::<$k>() { let (x, y) = { let $me = &*$crate::contexto::ver::<$k>(&o); let ($a, $m) = (&c.a, nombre.as_str()); let _ = ($a, $m); $e }; c.nuevo(x, &y)?; } Ok(()) }); } }
/// CONVERT_ONE_AND_ONE_TO_ONE
#[macro_export]
macro_rules! convierte2 { ($t:expr, $n:literal, $k:ty, $q:ty, |$me:ident, $you:ident, $a:ident, $m:ident, $y:ident| $e:expr) => { $t.insert($n, |c| { let ((o, n1), (q, n2)) = (c.uno::<$k>(), c.uno::<$q>()); let (x, y) = { let $me = &*$crate::contexto::ver::<$k>(&o); let $you = &*$crate::contexto::ver::<$q>(&q); let ($a, $m, $y) = (&c.a, n1.as_str(), n2.as_str()); let _ = ($a, $m, $y); $e }; c.nuevo(x, &y) }); } }
/// CREATE_ONE
#[macro_export]
macro_rules! crea { ($t:expr, $n:literal, |$a:ident| $e:expr) => { $t.insert($n, |c| { let (x, y) = { let $a = &c.a; $e }; c.nuevo(x, &y) }); } }

/// Matrix_formula sobre un objeto que aún no está en la lista.
pub fn con_formula<T: Data + Default>(c: &mut Ctx, me: &mut T, formula: &str) -> R<()> {
    let o: Obj = std::rc::Rc::new(std::cell::RefCell::new(Box::new(std::mem::take(me)) as Box<dyn Data>));
    let i = c.p.interprete();
    c.p.Matrix_formula(&o, formula, Some(&i), None)?;
    *me = std::mem::take(o.borrow_mut().as_any_mut().downcast_mut::<T>().expect("clase"));
    Ok(())
}
/// Una columna de textos puede tener huecos (nullptr).
pub trait ATextos { fn a_textos(self) -> Vec<String>; }
impl ATextos for Vec<String> { fn a_textos(self) -> Vec<String> { self } }
impl ATextos for Vec<Option<String>> { fn a_textos(self) -> Vec<String> { self.into_iter().map(Option::unwrap_or_default).collect() } }
