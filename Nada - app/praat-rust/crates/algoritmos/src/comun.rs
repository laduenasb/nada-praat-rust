// SPDX-License-Identifier: GPL-3.0-or-later
//! Piezas comunes: índices desde 1, redondeos de melder, reparto por hilos y listas de opciones.
pub use praat_melder::{throw, Context, MelderError, R};
pub use praat_numeros::largo::Largo;
pub use praat_numeros::{fma, isdefined, isundef, undefined, MAT, VEC};
use praat_numeros::largo;
use praat_objetos::thing::Data;
use std::ops::{Index, IndexMut};

pub type integer = i64;

/// Vector de lectura con índices desde 1.
#[derive(Clone, Copy)]
pub struct S1<'a, T = f64>(pub &'a [T]);
impl<T> Index<integer> for S1<'_, T> { type Output = T; #[inline] fn index(&self, i: integer) -> &T { &self.0[(i - 1) as usize] } }
/// Vector de escritura con índices desde 1.
pub struct M1<'a, T = f64>(pub &'a mut [T]);
impl<T> Index<integer> for M1<'_, T> { type Output = T; #[inline] fn index(&self, i: integer) -> &T { &self.0[(i - 1) as usize] } }
impl<T> IndexMut<integer> for M1<'_, T> { #[inline] fn index_mut(&mut self, i: integer) -> &mut T { &mut self.0[(i - 1) as usize] } }
/// Vector propio con índices desde 1.
#[derive(Clone, Default, Debug)]
pub struct V1<T = f64>(pub Vec<T>);
impl<T> Index<integer> for V1<T> { type Output = T; #[inline] fn index(&self, i: integer) -> &T { &self.0[(i - 1) as usize] } }
impl<T> IndexMut<integer> for V1<T> { #[inline] fn index_mut(&mut self, i: integer) -> &mut T { &mut self.0[(i - 1) as usize] } }
impl<T: Clone + Default> V1<T> {
    pub fn zero(n: integer) -> Self { V1(vec![T::default(); n.max(0) as usize]) }
    pub fn size(&self) -> integer { self.0.len() as integer }
}
/// `v.part (a, b)`: vacío si b < a.
pub fn part<T>(v: &[T], a: integer, b: integer) -> &[T] { if b < a { &[] } else { &v[(a - 1) as usize..b as usize] } }
pub fn part_mut<T>(v: &mut [T], a: integer, b: integer) -> &mut [T] { if b < a { &mut [] } else { &mut v[(a - 1) as usize..b as usize] } }

pub fn Melder_iroundUpToPowerOfTwo(x: integer) -> integer { let mut n = 1; while n < x { n *= 2 } n }
pub fn ifloor(x: f64) -> R<integer> { praat_numeros::Melder_ifloor(x) }
pub fn iceiling(x: f64) -> R<integer> { praat_numeros::Melder_iceiling(x) }
pub fn iround(x: f64) -> R<integer> { praat_numeros::Melder_iround(x) }
/// std::max y std::min de C++ (con NaN gana el primero).
#[inline] pub fn max(a: f64, b: f64) -> f64 { if a < b { b } else { a } }
#[inline] pub fn min(a: f64, b: f64) -> f64 { if b < a { b } else { a } }
/// Melder_clip
pub fn clip<T: PartialOrd>(low: T, x: T, high: T) -> T { if x < low { low } else if x > high { high } else { x } }
pub fn require(condicion: bool, texto: impl FnOnce() -> String) -> R<()> { if condicion { Ok(()) } else { throw(texto()) } }
pub fn d(x: f64) -> String { praat_melder::ftoa::double(x) }
/// Thing_messageName
pub fn messageName(me: &dyn Data) -> String {
    let clase = me.class_info().name;
    match &me.thing().name { Some(n) => format!("{clase} “{n}”"), None => clase.to_string() }
}
/// Copia sin nombre, como Data_copy.
pub fn copia<T: Clone + Data>(me: &T) -> T { let mut thee = me.clone(); thee.thing_mut().name = None; thee }

/// Se pone a cierto cuando `por_cuadros` usa más de un hilo: el resultado puede depender del número de procesadores.
pub static HUBO_HILOS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// MelderThread_PARALLEL con MelderThread_FOR sobre los cuadros; `crea` da el espacio de trabajo de cada hilo.
///
/// El reparto es el de MelderThread_run e influye en el resultado en Windows: ver `hilo_de_53_bits`.
pub fn por_cuadros<T: Send, W>(cuadros: &mut [T], por_hilo: usize, crea: impl Fn() -> R<W> + Sync, haz: impl Fn(&mut W, integer, &mut T) -> R<()> + Sync) -> R<()> {
    let n = cuadros.len();
    if n == 0 { return Ok(()) }
    let hilos = praat_melder::hilos::MelderThread_computeNumberOfThreads(n, por_hilo);
    if hilos > 1 { HUBO_HILOS.store(true, std::sync::atomic::Ordering::Relaxed) }
    // _errorFlag_ de MelderThread_FOR. El error se recoge al reunir los
    // hilos. Los otros dejan de trabajar antes del cuadro siguiente.
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    let fallo = AtomicBool::new(false);
    let marca = |e| { fallo.store(true, Relaxed); e };
    let trabaja = |primero: usize, c: &mut [T]| -> R<()> {
        let mut w = crea().map_err(marca)?;
        let total = c.len();
        for (i, x) in c.iter_mut().enumerate() {
            if fallo.load(Relaxed) { break }
            praat_melder::progreso::en_cuadro(i, total, || haz(&mut w, (primero + i) as integer, x)).map_err(marca)?;
        }
        Ok(())
    };
    let (base, resto) = (n / hilos, n % hilos);
    std::thread::scope(|s| {
        let (mut quedan, mut primero, mut v) = (cuadros, 1, vec![]);
        for k in 1..hilos {
            let (c, r) = quedan.split_at_mut(base + (k <= resto) as usize);
            let (t, p) = (&trabaja, primero);
            primero += c.len();
            quedan = r;
            let hilo = std::thread::Builder::new().spawn_scoped(s, move || {
                largo::hilo_de_53_bits(true);
                praat_numeros::numrandom::NUMrandom_setChannel(k as i64);
                t(p, c)
            }).map_err(|_| marca(MelderError("Couldn't start a thread. Contact the author.".into())))?;
            v.push(hilo);
        }
        praat_numeros::numrandom::NUMrandom_setChannel(0);
        let mio = trabaja(primero, quedan);
        v.into_iter().map(|h| h.join().expect("hilo")).fold(mio, |a, b| if a.is_err() { a } else { b })
    })
}

/// Opciones de un *_enums.h: número, constante y texto del menú.
#[macro_export]
macro_rules! opciones {
    ($t:ident, $def:ident, $($n:literal $c:ident $s:literal),+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $t(pub i32);
        impl $t {
            pub const UNDEFINED: Self = Self(-1);
            $(pub const $c: Self = Self($n);)+
            pub const DEFAULT: Self = Self::$def;
            pub const TEXTOS: &'static [(i32, &'static str)] = &[$(($n, $s)),+];
            pub fn text(self) -> &'static str { Self::TEXTOS.iter().find(|x| x.0 == self.0).map_or("", |x| x.1) }
            pub fn value(s: &str) -> Self { Self::TEXTOS.iter().find(|x| praat_numeros::Melder_equ_firstCharacterCaseInsensitive(x.1, s)).map_or(Self::UNDEFINED, |x| Self(x.0)) }
        }
    };
}
/// melder/complex.h: con fma, al contrario que el producto de std::complex.
pub fn dcomplex_mul(a: praat_numeros::numcomplex::dcomplex, b: praat_numeros::numcomplex::dcomplex) -> praat_numeros::numcomplex::dcomplex { praat_numeros::numcomplex::dcomplex(praat_numeros::fma(a.re, b.re, -(a.im * b.im)), praat_numeros::fma(a.im, b.re, a.re * b.im)) }
/// `m.horizontalBand (a, b)` y `m.verticalBand (a, b)`, copiadas.
pub fn banda(m: &MAT, a: integer, b: integer) -> MAT { let mut r = MAT::zero((b - a + 1).max(0) as usize, m.ncol); for i in 1..=r.nrow { r.row_mut(i).copy_from_slice(m.row(i + a as usize - 1)) } r }
pub fn columnas(m: &MAT, a: integer, b: integer) -> MAT { let mut r = MAT::zero(m.nrow, (b - a + 1).max(0) as usize); for i in 1..=r.nrow { r.row_mut(i).copy_from_slice(part(m.row(i), a, b)) } r }
pub fn columna(m: &MAT, j: integer) -> VEC { (1..=m.nrow).map(|i| m[(i, j as usize)]).collect() }
/// fixAndCheckRowRange, fixAndCheckColumnRange (melder_require.h); `que` es «row» o «column».
pub fn rango(from: &mut integer, to: &mut integer, n: integer, minimo: integer, que: &str) -> R<()> {
    if *from == 0 { *from = 1 }
    if *to == 0 { *to = n }
    require(*from >= 1, || format!("The first {que} should be at least 1, not {from}."))?;
    let ultimo = *from + (minimo - 1);
    require(*to >= ultimo, || format!("The last {que} should be at least {ultimo}, not {to}, because the new matrix should contain at least {minimo} {que}s (the first {que} is {from})."))?;
    require(*to <= n, || format!("The last {que} should be at most the number of {que}s ({n}), not{to}."))
}
pub fn part_MAT(m: &MAT, r1: integer, r2: integer, c1: integer, c2: integer) -> MAT { columnas(&banda(m, r1, r2), c1, c2) }
pub fn nombre(me: &dyn Data) -> Option<&str> { me.thing().name.as_deref() }

/// Contexto sin interfaz para las expresiones sin Interpreter de Praat.
pub fn interprete_local() -> praat_interprete::Praat {
    struct Local;
    impl praat_interprete::anfitrion::Anfitrion for Local {
        fn escribe_info(&self, _: &str) {}
        fn aviso(&self, _: &str) {}
        fn efectos_permitidos(&self) -> bool { false }
    }
    praat_interprete::Praat::new(std::rc::Rc::new(Local))
}
