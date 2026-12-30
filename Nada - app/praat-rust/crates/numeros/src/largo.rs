// SPDX-License-Identifier: GPL-3.0-or-later
//! El `longdouble` de Praat (80 bits en x86-64) y el PAIRWISE_SUM de melder/PAIRWISE_SUM.h (Paul Boersma, David Weenink).
//!
//! Dos versiones de `Largo`:
//! - sin la opción `x87`, un par de f64 (unos 106 bits), que se redondea una sola vez, al final;
//! - con ella (de serie), los 80 bits: en x86-64, `X87`, con las instrucciones del coprocesador; en otros procesadores, `Emulado`,
//!   con enteros: mantisa de 64 bits redondeada en cada operación, y el mismo margen de exponente. Dan los mismos bits (véanse las pruebas).
use crate::cmath::log;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

#[cfg(not(feature = "x87"))]
pub type Largo = Par;
#[cfg(all(feature = "x87", target_arch = "x86_64"))]
pub type Largo = X87;
#[cfg(all(feature = "x87", not(target_arch = "x86_64")))]
pub type Largo = Emulado;

macro_rules! asignaciones { ($t:ident) => {
    impl $t {
        pub fn abs(self) -> $t { if self < 0.0 { $t::from(0.0) - self } else { self } }
    }
    impl AddAssign for $t { #[inline] fn add_assign(&mut self, b: Self) { *self = *self + b } }
    impl SubAssign for $t { #[inline] fn sub_assign(&mut self, b: Self) { *self = *self - b } }
    impl MulAssign for $t { #[inline] fn mul_assign(&mut self, b: Self) { *self = *self * b } }
    impl DivAssign for $t { #[inline] fn div_assign(&mut self, b: Self) { *self = *self / b } }
    impl From<$t> for f64 { #[inline] fn from(x: $t) -> f64 { x.f64() } }
    impl Default for $t { fn default() -> Self { Self::from(0.0) } }
} }
macro_rules! raices { ($t:ident) => { impl $t {
        pub fn sqrt(self) -> $t {
            let x = self.par();
            let s = x.hi.sqrt();
            if !(s > 0.0) || !s.is_finite() { return $t::from(s) }
            let r = x - Par::producto(s, s);
            $t::compone(quick(s, r.hi / (2.0 * s)), 0)
        }
} } }
raices! { Par }
raices! { Emulado }
asignaciones! { Par }
asignaciones! { Emulado }
#[cfg(target_arch = "x86_64")]
asignaciones! { X87 }

// 0: todavía sin poner; si no, los bits de precisión del hilo.
thread_local! { static BITS: std::cell::Cell<u8> = const { std::cell::Cell::new(0) } }
/// En Praat para Windows los hilos secundarios de MelderThread nacen con el x87 a 53 bits de precisión, y solo el principal calcula
/// el `longdouble` con 64: el resultado de una orden con hilos depende de cuántos haya. Esto pone el hilo actual como uno u otro.
/// Solo afecta a la versión `x87`.
pub fn hilo_de_53_bits(si: bool) {
    BITS.set(if si { 53 } else { 64 });
    #[cfg(target_arch = "x86_64")]
    { let n = if si { 0x27Fu16 } else { 0x37F };
      // SAFETY: palabra de control del x87: todo enmascarado, al más próximo, 53 o 64 bits. Rust no usa el x87 en x86-64.
      unsafe { std::arch::asm!("fldcw word ptr [{n}]", n = in(reg) &n, options(nostack)) } }
}

// ---- Par de f64
#[derive(Clone, Copy, Debug)]
pub struct Par { hi: f64, lo: f64 }

#[inline]
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}
#[inline]
fn quick(a: f64, b: f64) -> Par {
    let s = a + b;
    if s.is_finite() { Par { hi: s, lo: b - (s - a) } } else { Par { hi: s, lo: 0.0 } }
}
/// Producto exacto (Dekker), sin necesidad de FMA.
#[inline]
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    if !p.is_finite() { return (p, 0.0) }
    if a.abs() > 1e150 || b.abs() > 1e150 || p.abs() < 1e-280 {
        // Fuera del margen seguro se escala, sin perder nada.
        if p == 0.0 { return (p, 0.0) }
        let (ea, eb) = (exponente(a), exponente(b));
        let (a, b) = (a * potencia2(-ea / 2) * potencia2(-ea + ea / 2), b * potencia2(-eb / 2) * potencia2(-eb + eb / 2));
        let (h, l) = dekker(a, b);
        let e = ea + eb;
        return (p, (l + (h - p * potencia2(-e / 2) * potencia2(-e + e / 2))) * potencia2(e / 2) * potencia2(e - e / 2));
    }
    dekker(a, b)
}
#[inline]
fn dekker(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    let parte = |x: f64| { let t = 134217729.0 * x; let h = t - (t - x); (h, x - h) };
    let ((ah, al), (bh, bl)) = (parte(a), parte(b));
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}
fn exponente(x: f64) -> i32 {
    let e = (x.to_bits() >> 52 & 0x7FF) as i32;
    if e == 0 { exponente(x * 18014398509481984.0) - 54 } else { e - 1023 }
}
fn potencia2(e: i32) -> f64 { f64::from_bits(((e.clamp(-1022, 1023) + 1023) as u64) << 52) }
/// x · 2^e sin redondeos intermedios.
fn ldexp(x: f64, e: i64) -> f64 {
    let mut e = e.clamp(-4000, 4000) as i32;
    let mut x = x;
    while e > 1000 { x *= potencia2(1000); e -= 1000 }
    if e < -1000 && x != 0.0 {
        // Un solo paso hacia los subnormales, para no redondear dos veces.
        let ex = exponente(x);
        x *= potencia2(-ex);
        e += ex;
        if e < -1022 { return if e < -1080 { x * 0.0 } else { x * potencia2(-1022) * potencia2(e + 1022) } }
    }
    x * potencia2(e)
}
impl From<f64> for Par { #[inline] fn from(x: f64) -> Self { Par { hi: x, lo: 0.0 } } }
impl Add for Par {
    type Output = Par;
    #[inline]
    fn add(self, b: Par) -> Par {
        let (s, e) = two_sum(self.hi, b.hi);
        if !s.is_finite() { return Par { hi: s, lo: 0.0 } }
        let (t, f) = two_sum(self.lo, b.lo);
        let r = quick(s, e + t);
        quick(r.hi, r.lo + f)
    }
}
impl Sub for Par { type Output = Par; #[inline] fn sub(self, b: Par) -> Par { self + Par { hi: -b.hi, lo: -b.lo } } }
impl Mul for Par {
    type Output = Par;
    #[inline]
    fn mul(self, b: Par) -> Par {
        let (p, e) = two_prod(self.hi, b.hi);
        if !p.is_finite() { return Par { hi: p, lo: 0.0 } }
        quick(p, e + (self.hi * b.lo + self.lo * b.hi))
    }
}
impl Div for Par {
    type Output = Par;
    fn div(self, b: Par) -> Par {
        let q1 = self.hi / b.hi;
        if !q1.is_finite() || !b.hi.is_finite() { return Par { hi: q1, lo: 0.0 } }
        let r = self - b * Par::from(q1);
        let q2 = r.hi / b.hi;
        let r = r - b * Par::from(q2);
        quick(q1, q2) + Par::from(r.hi / b.hi)
    }
}
impl Par {
    #[inline]
    pub fn f64(self) -> f64 { self.hi }
    #[inline]
    pub fn producto(a: f64, b: f64) -> Par { let (hi, lo) = two_prod(a, b); Par { hi, lo } }
    pub fn entero(n: i64) -> Par { quick((n >> 32) as f64 * 4294967296.0, (n & 0xFFFF_FFFF) as f64) }
    fn partes(self) -> (Par, i64) {
        let e = exponente(self.hi) as i64;
        (Par { hi: ldexp(self.hi, -e), lo: ldexp(self.lo, -e) }, e)
    }
    fn compone(m: Par, e: i64) -> Par { Par { hi: ldexp(m.hi, e), lo: ldexp(m.lo, e) } }
    fn par(self) -> Par { self }
    /// `powl` para una base que no es negativa.
    pub fn powl(self, y: Par) -> Par { powl(self, y) }
    /// Con precisión de f64.
    pub fn cosl(self) -> Par { Par { hi: crate::cos(self.hi), lo: 0.0 } }
    pub fn logl(self) -> Par { Par { hi: crate::log(self.hi), lo: 0.0 } }
    pub fn sinl(self) -> Par { Par { hi: crate::sin(self.hi), lo: 0.0 } }
}
impl PartialOrd<f64> for Par { fn partial_cmp(&self, b: &f64) -> Option<std::cmp::Ordering> { (*self - Par::from(*b)).hi.partial_cmp(&0.0) } }
impl PartialEq<f64> for Par { fn eq(&self, b: &f64) -> bool { self.hi == *b && self.lo == 0.0 } }

/// e^x para |x| < 1.
fn exp_par(x: Par) -> Par {
    let r = Par { hi: x.hi / 1024.0, lo: x.lo / 1024.0 };
    // e^r − 1 por su serie, y luego diez veces (1 + s)² − 1.
    let (mut termino, mut s) = (r, r);
    for k in 2..=9 {
        termino = termino * r / Par::from(k as f64);
        s += termino;
    }
    for _ in 0..10 { s = s + s + s * s }
    s + Par::from(1.0)
}
const LN2: Par = Par { hi: 0.6931471805599453, lo: 2.3190468138462996e-17 };
fn powl<T>(x: T, y: T) -> T where T: Copy + ParaPowl {
    let (xd, yd) = (x.a_f64(), y.a_f64());
    if yd == 0.0 || x.es_uno() { return T::de_f64(1.0) }
    if !x.finito() || !yd.is_finite() || x.es_cero() { return T::de_f64(crate::cmath::pow(if x.es_cero() || !x.finito() { xd } else if x.mayor_que_uno() { 2.0 } else { 0.5 }, yd)) }
    let (mut m, mut e) = x.divide();
    if m.hi > 1.4142135623730951 { m = Par { hi: m.hi * 0.5, lo: m.lo * 0.5 }; e += 1 }
    // ln m con dos correcciones de Newton.
    let mut l = Par::from(log(m.hi));
    for _ in 0..2 { l = l + m * exp_par(Par { hi: -l.hi, lo: -l.lo }) - Par::from(1.0) }
    let t = y.a_par() * (l + Par::from(e as f64) * LN2);
    if t.hi.abs() > 1e5 { return T::de_f64(if t.hi > 0.0 { f64::INFINITY } else { 0.0 }) }
    let n = (t.hi / LN2.hi).round();
    T::junta(exp_par(t - Par::from(n) * LN2), n as i64)
}
pub trait ParaPowl {
    fn a_f64(self) -> f64;
    fn de_f64(x: f64) -> Self;
    fn finito(self) -> bool;
    fn es_cero(self) -> bool;
    fn es_uno(self) -> bool;
    fn mayor_que_uno(self) -> bool;
    fn divide(self) -> (Par, i64);
    fn junta(m: Par, e: i64) -> Self;
    fn a_par(self) -> Par;
}
macro_rules! para_powl { ($t:ident) => {
    impl ParaPowl for $t {
        fn a_f64(self) -> f64 { self.f64() }
        fn de_f64(x: f64) -> Self { Self::from(x) }
        fn finito(self) -> bool { self.es_finito() }
        fn es_cero(self) -> bool { self.nulo() }
        fn es_uno(self) -> bool { self == 1.0 }
        fn mayor_que_uno(self) -> bool { self > 1.0 }
        fn divide(self) -> (Par, i64) { self.partes() }
        fn junta(m: Par, e: i64) -> Self { Self::compone(m, e) }
        fn a_par(self) -> Par { self.par() }
    }
} }
para_powl! { Par }
para_powl! { Emulado }
#[cfg(target_arch = "x86_64")]
para_powl! { X87 }
impl Par {
    fn es_finito(self) -> bool { self.hi.is_finite() }
    fn nulo(self) -> bool { self.hi == 0.0 }
}

// ---- 80 bits con enteros
/// Valor: ±man · 2^exp con el bit 63 de `man` puesto; cero, infinito y NaN van en `especial`.
#[derive(Clone, Copy, Debug)]
pub struct Emulado { man: u64, exp: i32, neg: bool, especial: Option<f64> }

impl Emulado {
    fn raro(x: f64) -> Emulado { Emulado { man: 0, exp: 0, neg: false, especial: Some(x) } }
    /// Redondea m · 2^exp a 64 bits, al par más próximo. El bit más bajo de `m` puede ser «pegajoso».
    fn redondea(neg: bool, exp: i32, m: u128) -> Emulado {
        let r = Emulado::redondea64(neg, exp, m);
        if BITS.get() == 53 && r.especial.is_none() { Emulado::a53(neg, exp, m) } else { r }
    }
    /// Un solo redondeo a 53 bits, con el margen de exponente de 80 bits.
    #[cold]
    fn a53(neg: bool, exp: i32, m: u128) -> Emulado {
        let sobra = 128 - m.leading_zeros() as i32 - 53;
        if sobra <= 0 { return Emulado::redondea64(neg, exp, m) }
        let (alto, bajo, mitad) = (m >> sobra, m & ((1u128 << sobra) - 1), 1u128 << (sobra - 1));
        Emulado::redondea64(neg, exp + sobra, alto + (bajo > mitad || bajo == mitad && alto & 1 == 1) as u128)
    }
    fn redondea64(neg: bool, exp: i32, m: u128) -> Emulado {
        if m == 0 { return Emulado::raro(0.0) }
        let sobra = 64 - m.leading_zeros() as i32;
        let (mut man, mut e) = if sobra <= 0 { ((m as u64) << -sobra, exp + sobra) } else {
            let bajo = m & ((1u128 << sobra) - 1);
            let mitad = 1u128 << (sobra - 1);
            let mut alto = m >> sobra;
            if bajo > mitad || bajo == mitad && alto & 1 == 1 { alto += 1 }
            if alto >> 64 != 0 { (1u64 << 63, exp + sobra + 1) } else { (alto as u64, exp + sobra) }
        };
        if e + 63 > 16383 { return Emulado::raro(if neg { f64::NEG_INFINITY } else { f64::INFINITY }) }
        if e < -16445 {
            // Subnormales de 80 bits.
            let d = -16445 - e;
            if d > 64 { return Emulado::raro(0.0) }
            let m = man as u128;
            let (alto, bajo, mitad) = (m >> d, m & ((1u128 << d) - 1), 1u128 << (d - 1));
            let alto = alto + (bajo > mitad || bajo == mitad && alto & 1 == 1) as u128;
            if alto == 0 { return Emulado::raro(0.0) }
            let z = (alto as u64).leading_zeros();
            man = (alto as u64) << z;
            e = -16445 - z as i32;
        }
        Emulado { man, exp: e, neg, especial: None }
    }
    pub fn f64(self) -> f64 {
        if let Some(x) = self.especial { return x }
        let prec = (self.exp + 63 + 1074 + 1).min(53);
        let v = if prec < 0 { 0.0 } else {
            let quita = 64 - prec;
            let m = self.man as u128;
            let (alto, bajo, mitad) = (m >> quita, m & ((1u128 << quita) - 1), 1u128 << (quita - 1));
            let alto = alto + (bajo > mitad || bajo == mitad && alto & 1 == 1) as u128;
            ldexp(alto as f64, (self.exp + quita) as i64)
        };
        if self.neg { -v } else { v }
    }
    pub fn producto(a: f64, b: f64) -> Emulado { Emulado::from(a) * Emulado::from(b) }
    pub fn entero(n: i64) -> Emulado { Emulado::redondea64(n < 0, 0, n.unsigned_abs() as u128) }
    fn es_finito(self) -> bool { self.especial.map_or(true, |x| x.is_finite()) }
    fn nulo(self) -> bool { self.especial == Some(0.0) }
    fn par(self) -> Par {
        if let Some(x) = self.especial { return Par::from(x) }
        let (alto, bajo) = (self.man >> 11 << 11, self.man & 0x7FF);
        let s = if self.neg { -1.0 } else { 1.0 };
        quick(s * ldexp(alto as f64, self.exp as i64), s * ldexp(bajo as f64, self.exp as i64))
    }
    fn partes(self) -> (Par, i64) { (Emulado { exp: -63, ..self }.par(), self.exp as i64 + 63) }
    fn compone(m: Par, e: i64) -> Emulado {
        let r = Emulado::from(m.hi) + Emulado::from(m.lo);
        if r.especial.is_some() { return r }
        Emulado::redondea(r.neg, (r.exp as i64 + e).clamp(-40000, 40000) as i32, r.man as u128)
    }
    pub fn powl(self, y: Emulado) -> Emulado { powl(self, y) }
    /// Con precisión de f64.
    pub fn cosl(self) -> Emulado { Emulado::from(crate::cos(self.f64())) }
    pub fn sinl(self) -> Emulado { Emulado::from(crate::sin(self.f64())) }
    pub fn logl(self) -> Emulado { Emulado::from(crate::log(self.f64())) }
}
impl From<f64> for Emulado {
    fn from(x: f64) -> Emulado {
        if x == 0.0 || !x.is_finite() { return Emulado::raro(x) }
        let b = x.to_bits();
        let (e, f) = ((b >> 52 & 0x7FF) as i32, b & ((1 << 52) - 1));
        let (m, e) = if e == 0 { (f, -1074) } else { (f | 1 << 52, e - 1075) };
        let z = m.leading_zeros();
        Emulado { man: m << z, exp: e - z as i32, neg: x < 0.0, especial: None }
    }
}
impl Add for Emulado {
    type Output = Emulado;
    fn add(self, b: Emulado) -> Emulado {
        match (self.especial, b.especial) {
            (Some(x), Some(y)) => return Emulado::raro(x + y),
            (Some(x), None) => return if x == 0.0 { b } else { Emulado::raro(x) },
            (None, Some(y)) => return if y == 0.0 { self } else { Emulado::raro(y) },
            _ => {}
        }
        let (g, p) = if (self.exp, self.man) >= (b.exp, b.man) { (self, b) } else { (b, self) };
        let d = (g.exp - p.exp) as u32;
        let mg = (g.man as u128) << 62;
        let mp = (p.man as u128) << 62;
        let mp = if d == 0 { mp } else if d > 125 { 1 } else { mp >> d | (mp & ((1u128 << d) - 1) != 0) as u128 };
        Emulado::redondea(g.neg, g.exp - 62, if g.neg == p.neg { mg + mp } else { mg - mp })
    }
}
impl std::ops::Neg for Emulado {
    type Output = Emulado;
    fn neg(self) -> Emulado { match self.especial { Some(x) => Emulado::raro(-x), None => Emulado { neg: !self.neg, ..self } } }
}
impl Sub for Emulado { type Output = Emulado; fn sub(self, b: Emulado) -> Emulado { self + -b } }
impl Mul for Emulado {
    type Output = Emulado;
    fn mul(self, b: Emulado) -> Emulado {
        if self.especial.is_some() || b.especial.is_some() { return Emulado::raro(self.reducido() * b.reducido()) }
        Emulado::redondea(self.neg != b.neg, self.exp + b.exp, self.man as u128 * b.man as u128)
    }
}
impl Div for Emulado {
    type Output = Emulado;
    fn div(self, b: Emulado) -> Emulado {
        if self.especial.is_some() || b.especial.is_some() { return Emulado::raro(self.reducido() / b.reducido()) }
        let n = (self.man as u128) << 64;
        let (q, r) = (n / b.man as u128, n % b.man as u128);
        // Un bit más de cociente y otro pegajoso: q puede tener solo 64 bits.
        let (r2, d) = (r << 1, b.man as u128);
        let (q, r) = (q << 1 | (r2 >= d) as u128, if r2 >= d { r2 - d } else { r2 });
        Emulado::redondea(self.neg != b.neg, self.exp - b.exp - 66, q << 1 | (r != 0) as u128)
    }
}
impl Emulado {
    /// Para operar con ceros, infinitos y NaN basta el signo del otro.
    fn reducido(self) -> f64 { self.especial.unwrap_or(if self.neg { -1.0 } else { 1.0 }) }
}
impl PartialOrd<f64> for Emulado {
    fn partial_cmp(&self, b: &f64) -> Option<std::cmp::Ordering> { (*self - Emulado::from(*b)).reducido().partial_cmp(&0.0) }
}
impl PartialEq<f64> for Emulado { fn eq(&self, b: &f64) -> bool { self.partial_cmp(b) == Some(std::cmp::Ordering::Equal) } }

// ---- 80 bits con el coprocesador
/// Los 10 bytes del formato extendido: mantisa, y signo con exponente.
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy, Debug)]
#[repr(C, align(16))]
pub struct X87 { man: u64, se: u16 }

/// Lo que se hace con dos valores (el primero queda en st(1) y el segundo en st) o con uno.
#[cfg(target_arch = "x86_64")]
macro_rules! x87 {
    ($($i:literal)*; $($n:ident = $v:expr),*) => { {
        if BITS.get() == 0 { hilo_de_53_bits(false) }
        let mut r = std::mem::MaybeUninit::<X87>::uninit();
        // SAFETY: lee los operandos, escribe los 10 bytes de `r` y deja la pila de x87 como estaba.
        unsafe {
            std::arch::asm!($($i,)* "fstp tbyte ptr [{r}]", r = in(reg) r.as_mut_ptr(), $($n = in(reg) $v,)*
                out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _, out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _, options(nostack));
            r.assume_init()
        }
    } }
}
#[cfg(target_arch = "x86_64")]
impl X87 {
    #[inline]
    pub fn f64(self) -> f64 {
        let mut r = 0f64;
        // SAFETY: lee 10 bytes y escribe 8.
        unsafe { std::arch::asm!("fld tbyte ptr [{a}]", "fstp qword ptr [{r}]", a = in(reg) &self, r = in(reg) &mut r, out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _, out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _, options(nostack)) }
        r
    }
    #[inline]
    pub fn producto(a: f64, b: f64) -> X87 { x87!("fld qword ptr [{a}]" "fmul qword ptr [{b}]"; a = &a, b = &b) }
    #[inline]
    pub fn entero(n: i64) -> X87 { x87!("fild qword ptr [{n}]"; n = &n) }
    pub fn sqrt(self) -> X87 { x87!("fld tbyte ptr [{a}]" "fsqrt"; a = &self) }
    /// `cosl` y `sinl` de mingw: las instrucciones fcos y fsin (|x| < 2^63).
    pub fn cosl(self) -> X87 { if self.exponente() > 62 { return X87::from(crate::cos(self.f64())) } x87!("fld tbyte ptr [{a}]" "fcos"; a = &self) }
    pub fn sinl(self) -> X87 { if self.exponente() > 62 { return X87::from(crate::sin(self.f64())) } x87!("fld tbyte ptr [{a}]" "fsin"; a = &self) }
    /// `logl` de mingw: fldln2 y fyl2x.
    pub fn logl(self) -> X87 {
        if self.man == 0 || self.se >> 15 == 1 || !self.es_finito() { return X87::from(crate::log(self.f64())) }
        x87!("fldln2" "fld tbyte ptr [{a}]" "fyl2x"; a = &self)
    }
    pub fn powl(self, y: X87) -> X87 { powl(self, y) }
    /// El del bit más alto de la mantisa.
    fn exponente(self) -> i32 { (self.se & 0x7FFF) as i32 - 16383 }
    fn es_finito(self) -> bool { self.se & 0x7FFF != 0x7FFF }
    fn nulo(self) -> bool { self.man == 0 && self.se & 0x7FFF == 0 }
    fn par(self) -> Par {
        if self.man == 0 || !self.es_finito() { return Par::from(self.f64()) }
        let (alto, bajo) = (self.man >> 11 << 11, self.man & 0x7FF);
        let (s, e) = (if self.se >> 15 == 1 { -1.0 } else { 1.0 }, self.exponente().max(-16382) as i64 - 63);
        quick(s * ldexp(alto as f64, e), s * ldexp(bajo as f64, e))
    }
    /// Un valor que no es cero: mantisa entre 1 y 2, y exponente.
    fn partes(self) -> (Par, i64) {
        if self.se & 0x7FFF == 0 { let (m, e) = (self * X87::entero(1 << 62) * X87::entero(1 << 62)).partes(); return (m, e - 124) }
        (X87 { man: self.man, se: self.se & 0x8000 | 16383 }.par(), self.exponente() as i64)
    }
    fn compone(m: Par, e: i64) -> X87 {
        let r = X87::from(m.hi) + X87::from(m.lo); let e = e.clamp(-40000, 40000) as i32;
        x87!("fild dword ptr [{e}]" "fld tbyte ptr [{m}]" "fscale" "fstp st(1)"; e = &e, m = &r)
    }
}
#[cfg(target_arch = "x86_64")]
impl From<f64> for X87 { #[inline] fn from(x: f64) -> X87 { x87!("fld qword ptr [{x}]"; x = &x) } }
#[cfg(target_arch = "x86_64")]
macro_rules! operacion { ($T:ident $f:ident $i:literal) => { impl $T for X87 { type Output = X87; #[inline] fn $f(self, b: X87) -> X87 { x87!("fld tbyte ptr [{a}]" "fld tbyte ptr [{b}]" $i; a = &self, b = &b) } } } }
#[cfg(target_arch = "x86_64")]
operacion! { Add add "faddp st(1), st" }
#[cfg(target_arch = "x86_64")]
operacion! { Sub sub "fsubp st(1), st" }
#[cfg(target_arch = "x86_64")]
operacion! { Mul mul "fmulp st(1), st" }
#[cfg(target_arch = "x86_64")]
operacion! { Div div "fdivp st(1), st" }
#[cfg(target_arch = "x86_64")]
impl std::ops::Neg for X87 { type Output = X87; #[inline] fn neg(self) -> X87 { X87 { se: self.se ^ 0x8000, ..self } } }
#[cfg(target_arch = "x86_64")]
impl PartialOrd<f64> for X87 {
    #[inline]
    fn partial_cmp(&self, b: &f64) -> Option<std::cmp::Ordering> {
        let (mayor, menor, raro): (u8, u8, u8);
        // SAFETY: compara y deja la pila de x87 como estaba.
        unsafe { std::arch::asm!("fld qword ptr [{b}]", "fld tbyte ptr [{a}]", "fucomip st, st(1)", "fstp st(0)", "seta {x}", "setb {y}", "setp {z}", a = in(reg) self, b = in(reg) b, x = lateout(reg_byte) mayor, y = lateout(reg_byte) menor, z = lateout(reg_byte) raro,
            out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _, out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _, options(nostack)) }
        if raro != 0 { None } else { Some(mayor.cmp(&menor)) }
    }
}
#[cfg(target_arch = "x86_64")]
impl PartialEq<f64> for X87 { #[inline] fn eq(&self, b: &f64) -> bool { self.partial_cmp(b) == Some(std::cmp::Ordering::Equal) } }

/// PAIRWISE_SUM: los grupos de 1, 2, 4… 32 términos que sobran y luego los de 64, combinados de dos en dos.
/// `termino` se llama en orden, una vez por elemento.
pub fn pairwise(n: usize, mut termino: impl FnMut(usize) -> Largo) -> Largo {
    #[inline]
    fn bloque(k: u32, i: &mut usize, t: &mut impl FnMut(usize) -> Largo) -> Largo {
        if k == 0 { *i += 1; return t(*i) }
        let a = bloque(k - 1, i, t);
        a + bloque(k - 1, i, t)
    }
    let mut suma = Largo::from(0.0);
    let mut i = 0;
    for k in 0..6 { if n >> k & 1 == 1 { suma += bloque(k, &mut i, &mut termino) } }
    let mut pila: Vec<(Largo, u32)> = Vec::new();
    for _ in 0..n >> 6 {
        pila.push((bloque(6, &mut i, &mut termino), 6));
        while pila.len() > 1 && pila[pila.len() - 1].1 == pila[pila.len() - 2].1 {
            let (a, p) = pila.pop().unwrap();
            let u = pila.last_mut().unwrap();
            *u = (u.0 + a, p + 1);
        }
    }
    while let Some((a, _)) = pila.pop() { suma += a }
    suma
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn x87_y_par_coinciden_en_lo_exacto() {
        let mut s = 1u64;
        let mut azar = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
        for _ in 0..20000 {
            let e = |r: u64| f64::from_bits((r & !(0x7FF << 52)) | ((1023 - 20 + r % 41) << 52));
            let (a, b) = (e(azar()), e(azar()));
            assert_eq!((X87::from(a) / X87::from(b)).f64().to_bits().abs_diff((Par::from(a) / Par::from(b)).f64().to_bits()) <= 1, true);
            assert!((X87::producto(a, b).f64() - a * b).abs() <= (a * b).abs() * 3e-16);
            let (h, l) = two_prod(a, b);
            assert_eq!(l, a.mul_add(b, -h));
            assert_eq!(X87::from(a).f64(), a);
            assert_eq!(X87::from(a).par().f64(), a);
        }
    }
    /// El coprocesador y los enteros, bit a bit, con 64 y con 53 bits de precisión.
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn coprocesador_como_emulado() {
        let bits = |x: Emulado| match x.especial { Some(v) => if v.is_nan() { (1, 0x7FFF) } else { let y = X87::from(v); (y.man, y.se & 0x7FFF) },
            None => { let e = x.exp + 63 + 16383; if e <= 0 { (x.man >> (1 - e), (x.neg as u16) << 15) } else { (x.man, e as u16 | (x.neg as u16) << 15) } } };
        let bits2 = |y: X87| if y.f64().is_nan() { (1, 0x7FFF) } else if y.man == 0 || !y.es_finito() { (y.man, y.se & 0x7FFF) } else { (y.man, y.se) };
        let mut s = 88172645463325252u64;
        let mut azar = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
        for precision in [false, true] { hilo_de_53_bits(precision); for k in 0..200000u64 {
            let mut dato = || { let r = azar(); match r % 40 { 0 => 0.0, 1 => f64::INFINITY, 2 => f64::NAN, 3 => 5e-324, 4..=8 => (r >> 40) as f64 - 1000.0, 9..=25 => f64::from_bits(azar() & !(0x7FF << 52) | (1003 + r % 41) << 52), _ => f64::from_bits(azar()) } };
            let (a, b, c) = (dato(), dato(), dato());
            let (x, y, z) = (X87::from(a), X87::from(b), X87::from(c)); let (p, q, r) = (Emulado::from(a), Emulado::from(b), Emulado::from(c));
            for (h, e, que) in [(x + y, p + q, "+"), (x - y, p - q, "-"), (x * y, p * q, "*"), (x / y, p / q, "/"), (X87::producto(a, b), Emulado::producto(a, b), "producto"), (x * y + z, p * q + r, "*+"), (x / y - z, p / q - r, "/-"), (x * y * z / (x + z), p * q * r / (p + r), "todo")] {
                assert_eq!(bits2(h), bits(e), "{k} {que} {a:e} {b:e} {c:e} {precision}");
                if !e.f64().is_nan() { assert_eq!(h.f64(), e.f64(), "f64 {que} {a:e} {b:e} {c:e}"); 
                    // El emulado compara restando y pasando a f64: con infinitos o restas que se anulan en f64 no vale (el procesador sí).
                    if c.is_finite() && (h - z).f64() != 0.0 { assert_eq!(h.partial_cmp(&c), e.partial_cmp(&c)) }
                    assert!(h == h.f64() || (h - X87::from(h.f64())).man != 0);
                }
            }
            let n = azar() as i64; assert_eq!(bits2(X87::entero(n)), bits(Emulado::entero(n)));
            if a > 1e-300 && a.is_finite() && b.abs() < 50.0 { assert_eq!(bits2(x.powl(y)), bits(p.powl(q)), "powl {a:e} {b:e}") }
        } }
        hilo_de_53_bits(false);
    }
    #[test]
    fn potencias() {
        let p = |x: f64, y: f64| (Par::from(x).powl(Par::from(y)).f64(), X87::from(x).powl(X87::from(y)).f64());
        assert_eq!(p(2.0, 0.5), (2f64.sqrt(), 2f64.sqrt()));
        assert_eq!(p(3.0, 3.0), (27.0, 27.0));
        assert_eq!(p(1e-150, 3.0).0, 0.0);
        assert_eq!(X87::from(1e-150).powl(X87::from(3.0)).powl(X87::from(1.0) / X87::from(3.0)).f64(), 1e-150);
        assert_eq!((X87::from(1.7e308) + X87::from(1.7e308) - X87::from(1.7e308)).f64(), 1.7e308);
    }
}
