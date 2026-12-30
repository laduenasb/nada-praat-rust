// SPDX-License-Identifier: GPL-3.0-or-later
//! Las sumas por pares de melder/NUM.cpp (PAIRWISE_SUM, Paul Boersma) con el coprocesador de verdad, para que los vectores largos no tarden.
//! Dan los mismos bits que praat_numeros::largo::X87, que lo imita con enteros y es unas veinte veces más lento.
use std::arch::asm;
#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct Ext([u8; 16]);
macro_rules! con_pila { ($($t:tt)*) => { asm!($($t)*, out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _, out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _, options(nostack)) } }
// Árbol de sumas: s!(k, desplazamiento) deja en la pila la suma de 2^k términos.
macro_rules! hoja { (s $($o:tt)*) => { concat!("fld qword ptr [{x}", $($o,)* "]\n") }; (p $($o:tt)*) => { concat!("fld qword ptr [{x}", $($o,)* "]\nfmul qword ptr [{y}", $($o,)* "]\n") } }
macro_rules! b1 { ($q:ident $($o:tt)*) => { concat!(hoja!($q $($o)*), hoja!($q $($o)* "+8"), "faddp st(1), st\n") } }
macro_rules! b2 { ($q:ident $($o:tt)*) => { concat!(b1!($q $($o)*), b1!($q $($o)* "+16"), "faddp st(1), st\n") } }
macro_rules! b3 { ($q:ident $($o:tt)*) => { concat!(b2!($q $($o)*), b2!($q $($o)* "+32"), "faddp st(1), st\n") } }
macro_rules! b4 { ($q:ident $($o:tt)*) => { concat!(b3!($q $($o)*), b3!($q $($o)* "+64"), "faddp st(1), st\n") } }
macro_rules! b5 { ($q:ident $($o:tt)*) => { concat!(b4!($q $($o)*), b4!($q $($o)* "+128"), "faddp st(1), st\n") } }
macro_rules! b6 { ($q:ident $($o:tt)*) => { concat!(b5!($q $($o)*), b5!($q $($o)* "+256"), "faddp st(1), st\n") } }
macro_rules! bloque { ($q:ident, $x:expr $(, $y:ident = $ye:expr)?) => { unsafe { let mut r = Ext([0; 16]);
    con_pila!(b6!($q ""), "fstp tbyte ptr [{z}]", x = in(reg) $x, z = in(reg) r.0.as_mut_ptr() $(, $y = in(reg) $ye)?); r } } }
fn mas(a: &mut Ext, b: &Ext) { unsafe { con_pila!("fld tbyte ptr [{a}]", "fld tbyte ptr [{b}]", "faddp st(1), st", "fstp tbyte ptr [{a}]", a = in(reg) a.0.as_mut_ptr(), b = in(reg) b.0.as_ptr()) } }
/// El valor, dividido por n.
fn entre(a: &Ext, n: i64) -> f64 { let mut r = 0f64; unsafe { con_pila!("fld tbyte ptr [{a}]", "fild qword ptr [{n}]", "fdivp st(1), st", "fstp qword ptr [{r}]", a = in(reg) a.0.as_ptr(), n = in(reg) &n, r = in(reg) &mut r) } r }
/// Windows da a los hilos nuevos 53 bits; Praat calcula esto en el principal, con 64.
struct Control(u16);
impl Control { fn a_64_bits() -> Self { let (mut v, n) = (0u16, 0x37Fu16); unsafe { asm!("fnstcw word ptr [{v}]", "fldcw word ptr [{n}]", v = in(reg) &mut v, n = in(reg) &n, options(nostack)) } Control(v) } }
impl Drop for Control { fn drop(&mut self) { unsafe { asm!("fldcw word ptr [{v}]", v = in(reg) &self.0, options(nostack)) } } }
fn pares(n: usize, mut suma: Ext, bloque: impl Fn(usize) -> Ext) -> Ext {
    let mut i = n % 64;
    if n < 64 { return suma }
    let mut pila: Vec<(Ext, u32)> = Vec::new();
    for _ in 0..n >> 6 {
        pila.push((bloque(i), 6)); i += 64;
        while pila.len() > 1 && pila[pila.len() - 1].1 == pila[pila.len() - 2].1 { let (a, p) = pila.pop().unwrap(); let u = pila.last_mut().unwrap(); mas(&mut u.0, &a); u.1 = p + 1 }
    }
    while let Some((a, _)) = pila.pop() { mas(&mut suma, &a) }
    suma
}
// Los n % 64 primeros términos, con la suma siempre en la pila.
macro_rules! resto { ($q:ident, $avanza:tt) => { concat!("fldz\n",
    "test {n}, 1\njz 22f\n", hoja!($q ""), "faddp st(1), st\nadd {x}, 8\n", avanza!($avanza "8"), "22:\n",
    "test {n}, 2\njz 23f\n", b1!($q ""), "faddp st(1), st\nadd {x}, 16\n", avanza!($avanza "16"), "23:\n",
    "test {n}, 4\njz 24f\n", b2!($q ""), "faddp st(1), st\nadd {x}, 32\n", avanza!($avanza "32"), "24:\n",
    "test {n}, 8\njz 25f\n", b3!($q ""), "faddp st(1), st\nadd {x}, 64\n", avanza!($avanza "64"), "25:\n",
    "test {n}, 16\njz 26f\n", b4!($q ""), "faddp st(1), st\nadd {x}, 128\n", avanza!($avanza "128"), "26:\n",
    "test {n}, 32\njz 27f\n", b5!($q ""), "faddp st(1), st\n27:\n", "fstp tbyte ptr [{z}]\n") } }
macro_rules! avanza { ("" $n:tt) => { "" }; ("y" $n:tt) => { concat!("add {y}, ", $n, "\n") } }
fn sumas(x: &[f64]) -> Ext {
    let mut r = Ext([0; 16]);
    unsafe { con_pila!(resto!(s, ""), x = inout(reg) x.as_ptr() => _, n = in(reg) x.len(), z = in(reg) r.0.as_mut_ptr()) }
    pares(x.len(), r, |i| bloque!(s, x[i..].as_ptr()))
}
fn productos(x: &[f64], y: &[f64]) -> Ext {
    let mut r = Ext([0; 16]);
    unsafe { con_pila!(resto!(p, "y"), x = inout(reg) x.as_ptr() => _, y = inout(reg) y.as_ptr() => _, n = in(reg) x.len(), z = in(reg) r.0.as_mut_ptr()) }
    pares(x.len(), r, |i| bloque!(p, x[i..].as_ptr(), y = y[i..].as_ptr()))
}
pub fn suma(x: &[f64]) -> f64 { let _c = Control::a_64_bits(); entre(&sumas(x), 1) }
pub fn media(x: &[f64]) -> f64 { if x.is_empty() { return f64::NAN } let _c = Control::a_64_bits(); entre(&sumas(x), x.len() as i64) }
pub fn interior(x: &[f64], y: &[f64]) -> f64 { assert_eq!(x.len(), y.len()); let _c = Control::a_64_bits(); entre(&productos(x, y), 1) }
/// NUMstdev: (x - media) en doble, y su cuadrado en 80 bits.
pub fn desviacion(x: &[f64]) -> f64 {
    if x.len() < 2 { return f64::NAN }
    let m = media(x);
    let d: Vec<f64> = x.iter().map(|x| x - m).collect();
    let _c = Control::a_64_bits();
    entre(&productos(&d, &d), x.len() as i64 - 1).sqrt()
}
