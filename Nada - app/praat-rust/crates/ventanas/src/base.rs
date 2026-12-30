// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que en C++ da el lenguaje: punteros a objetos con herencia (sys/Thing.h) y cadenas de 16 bits (melder/melder_textencoding.cpp, Paul Boersma).
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use praat_melder::R;

/// Un puntero de C++: se copia, puede ser nulo y puede sobrevivir a su objeto, cuya memoria nunca se devuelve.
/// Solo se usa en el hilo de las ventanas, y ningún préstamo dura más que el acceso a un campo.
pub struct Ref<T>(pub(crate) *mut T);
impl<T> Copy for Ref<T> {}
impl<T> Clone for Ref<T> { fn clone(&self) -> Self { *self } }
impl<T> PartialEq for Ref<T> { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
impl<T> Eq for Ref<T> {}
impl<T> Default for Ref<T> { fn default() -> Self { nulo() } }
impl<T> std::fmt::Debug for Ref<T> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{:p}", self.0) } }
pub const fn nulo<T>() -> Ref<T> { Ref(std::ptr::null_mut()) }
impl<T> Ref<T> {
    pub fn nuevo(x: T) -> Self { Ref(Box::into_raw(Box::new(x))) }
    pub fn nulo(self) -> bool { self.0.is_null() }
    pub fn si(self) -> bool { !self.0.is_null() }
    /// static_cast a una clase hija: solo vale si el objeto lo es de verdad.
    pub fn como<U>(self) -> Ref<U> { Ref(self.0.cast()) }
    /// delete: solo cuando ya no lo mira nadie.
    pub fn borra(self) { if self.si() { drop(unsafe { Box::from_raw(self.0) }) } }
    pub(crate) fn p(self) -> XtPointer { self.0.cast() }
    pub(crate) fn de(p: XtPointer) -> Self { Ref(p.cast()) }
}
impl<T> Deref for Ref<T> { type Target = T; #[track_caller] fn deref(&self) -> &T { assert!(!self.0.is_null(), "puntero nulo"); unsafe { &*self.0 } } }
impl<T> DerefMut for Ref<T> { #[track_caller] fn deref_mut(&mut self) -> &mut T { assert!(!self.0.is_null(), "puntero nulo"); unsafe { &mut *self.0 } } }
pub type XtPointer = *mut std::ffi::c_void;

/// Declara una clase: el primer campo es la clase madre, así que un puntero vale también para ella.
#[macro_export]
macro_rules! clase {
    ($(#[$m:meta])* $s:ident as $r:ident : $madre:ident => $($abuela:ident),* ; { $($(#[$c:meta])* $v:vis $f:ident : $t:ty),* $(,)? }) => {
        $(#[$m])* #[repr(C)] #[derive(Default)] pub struct $s { pub madre: $madre, $($(#[$c])* $v $f: $t),* }
        impl std::ops::Deref for $s { type Target = $madre; fn deref(&self) -> &$madre { &self.madre } }
        impl std::ops::DerefMut for $s { fn deref_mut(&mut self) -> &mut $madre { &mut self.madre } }
        pub type $r = $crate::Ref<$s>;
        $(impl From<$crate::Ref<$s>> for $crate::Ref<$abuela> { fn from(x: $crate::Ref<$s>) -> Self { x.como() } })*
    };
}

/// MelderCallback más su jefe: en Rust la función ya lleva dentro el objeto para el que trabaja.
pub type Cb<E> = Option<Rc<dyn Fn(E) -> R<()>>>;
pub fn cb<E>(f: impl Fn(E) -> R<()> + 'static) -> Cb<E> { Some(Rc::new(f)) }

/// Melder_peek32toW, con el cero final.
pub fn w(s: &str) -> Vec<u16> { s.split('\0').next().unwrap().encode_utf16().chain([0]).collect() }
/// Melder_peekWto32
pub fn de_w(s: &[u16]) -> String { String::from_utf16_lossy(&s[..s.iter().position(|x| *x == 0).unwrap_or(s.len())]) }
/// Melder_killReturns_inplace
pub fn Melder_killReturns(s: &str) -> String {
    let mut a = String::with_capacity(s.len());
    let mut i = s.chars().peekable();
    while let Some(c) = i.next() {
        a.push(match c {
            '\r' => { if matches!(i.peek(), Some('\n' | '\u{85}')) { i.next(); } '\n' }
            '\u{85}' | '\u{c}' | '\u{2028}' | '\u{2029}' => '\n',
            c => c,
        });
    }
    a
}
/// Todos los LF pasan a CR/LF.
pub fn con_retornos(s: &str) -> String { s.replace('\n', "\r\n") }
/// Melder_clock
pub fn Melder_clock() -> f64 {
    thread_local!(static INICIO: std::time::Instant = std::time::Instant::now());
    INICIO.with(|i| i.elapsed().as_secs_f64())
}
