// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NUMlapack.h de Praat (David Weenink) sobre LAPACK 3.1.1, y lo que f2c añade en external/clapack/f2cP.h.
//! Las matrices van por columnas, como en Fortran; `lda` es la distancia entre columnas.
use crate::generado::{generado, llama};

mod base {
    use crate::cmath::{log10, pow};
    pub unsafe fn lsame_(a: *mut u8, b: *mut u8) -> bool { (*a).eq_ignore_ascii_case(&*b) }
    /// Praat lanza un error; aquí basta `info`, que ya lleva el número del parámetro.
    pub unsafe fn xerbla_(_quien: *mut u8, _info: *mut i64) -> i64 { 0 }
    /// Solo sirven para las opciones de `ilaenv_`, que no las mira.
    pub unsafe fn s_cat(_a: *mut u8, _b: *mut *mut u8, _c: *mut i64, _d: *mut i64, _e: i64) {}
    pub unsafe fn d_sign(a: *mut f64, b: *mut f64) -> f64 { let x = if *a >= 0.0 { *a } else { -*a }; if *b >= 0.0 { x } else { -x } }
    pub unsafe fn d_lg10(x: *mut f64) -> f64 { log10(*x) }
    pub unsafe fn pow_dd(a: *mut f64, b: *mut f64) -> f64 { pow(*a, *b) }
    pub unsafe fn pow_di(a: *mut f64, b: *mut i64) -> f64 {
        let (mut p, mut x, mut u) = (1.0, if *b < 0 { 1.0 / *a } else { *a }, (*b).unsigned_abs());
        while u != 0 { if u & 1 == 1 { p *= x } u >>= 1; if u != 0 { x *= x } }
        p
    }
    /// Las constantes que `dlamch_` averigua sobre la marcha.
    pub unsafe fn dlamch_(c: *mut u8) -> f64 {
        match (*c).to_ascii_uppercase() {
            b'E' => f64::EPSILON / 2.0,
            b'S' | b'U' => f64::MIN_POSITIVE,
            b'B' => 2.0,
            b'P' => f64::EPSILON,
            b'N' => 53.0,
            b'R' => 1.0,
            b'M' => -1021.0,
            b'L' => 1024.0,
            _ => f64::MAX,
        }
    }
    /// En la copia de Praat los nombres se guardan en textos de una sola letra, así que ninguno coincide nunca:
    /// el tamaño de bloque es siempre 1 y se usan las versiones sin bloques.
    pub unsafe fn ilaenv_(ispec: *mut i64, _nombre: *mut u8, _op: *mut u8, n1: *mut i64, n2: *mut i64, n3: *mut i64, _n4: *mut i64) -> i64 {
        match *ispec {
            1 | 7 | 10 | 11 => 1,
            2 | 5 => 2,
            3 => 0,
            4 => 6,
            6 => ((*n1).min(*n2) as f32 * 1.6f32) as i64,
            8 => 50,
            9 => 25,
            12..=16 => iparmq(*ispec, *n2, *n3),
            _ => -1,
        }
    }
    fn iparmq(ispec: i64, ilo: i64, ihi: i64) -> i64 {
        let nh = ihi - ilo + 1;
        let mut ns = 2;
        if nh >= 30 { ns = 4 }
        if nh >= 60 { ns = 10 }
        if nh >= 150 { ns = 10.max(nh / ((nh as f32).ln() / 2f32.ln() + 0.5).floor() as i64) }
        if nh >= 590 { ns = 64 }
        if nh >= 3000 { ns = 128 }
        if nh >= 6000 { ns = 256 }
        ns = 2.max(ns - ns % 2);
        match ispec {
            12 => 75,
            14 => 14,
            15 => ns,
            13 => if nh <= 500 { ns } else { ns * 3 / 2 },
            _ => if ns >= 14 { 2 } else { 0 },
        }
    }
}
generado! { "gen.rs", use super::base::*; }

fn letra(c: char) -> [u8; 2] { [c as u8, 0] }
macro_rules! l { ($c:expr) => { letra($c).as_mut_ptr() } }

pub fn dlamch(c: char) -> f64 { unsafe { base::dlamch_(l!(c)) } }
fn cabe(a: &[f64], lda: i64, n: i64) { assert!(lda >= 1 && n >= 0 && (n == 0 || a.len() as i64 >= lda * n), "matriz demasiado pequeña para LAPACK") }

/// Factorización de Cholesky sin bloques. Devuelve `info`.
pub fn dpotf2(uplo: char, mut n: i64, a: &mut [f64], mut lda: i64) -> i64 {
    cabe(a, lda, n);
    let mut info = 0;
    unsafe { llama!(dpotf2_(l!(uplo), &mut n, a.as_mut_ptr(), &mut lda, &mut info)) };
    info
}
/// Inversa de una matriz triangular.
pub fn dtrtri(uplo: char, diag: char, mut n: i64, a: &mut [f64], mut lda: i64) -> i64 {
    cabe(a, lda, n);
    let mut info = 0;
    unsafe { llama!(dtrtri_(l!(uplo), l!(diag), &mut n, a.as_mut_ptr(), &mut lda, &mut info)) };
    info
}
pub fn dtrti2(uplo: char, diag: char, mut n: i64, a: &mut [f64], mut lda: i64) -> i64 {
    cabe(a, lda, n);
    let mut info = 0;
    unsafe { llama!(dtrti2_(l!(uplo), l!(diag), &mut n, a.as_mut_ptr(), &mut lda, &mut info)) };
    info
}
/// Factorización de una matriz simétrica (Bunch-Kaufman). Devuelve los pivotes e `info`.
pub fn dsytrf(uplo: char, mut n: i64, a: &mut [f64], mut lda: i64, work: &mut [f64]) -> (Vec<i64>, i64) {
    cabe(a, lda, n);
    let (mut info, mut ipiv, mut lwork) = (0, vec![0i64; n as usize], work.len() as i64);
    unsafe { llama!(dsytrf_(l!(uplo), &mut n, a.as_mut_ptr(), &mut lda, ipiv.as_mut_ptr(), work.as_mut_ptr(), &mut lwork, &mut info)) };
    (ipiv, info)
}
pub fn dsytri(uplo: char, mut n: i64, a: &mut [f64], mut lda: i64, ipiv: &mut [i64], work: &mut [f64]) -> i64 {
    cabe(a, lda, n);
    assert!(ipiv.len() as i64 >= n && work.len() as i64 >= n);
    let mut info = 0;
    unsafe { llama!(dsytri_(l!(uplo), &mut n, a.as_mut_ptr(), &mut lda, ipiv.as_mut_ptr(), work.as_mut_ptr(), &mut info)) };
    info
}
/// Valores singulares de una matriz de m × n (m ≤ n) con jobu = "S" y jobvt = "O", como en SVD.cpp:
/// `a` recibe las primeras m filas de Vᵀ, y `u` (m × m), la U.
pub fn dgesvd_so(mut m: i64, mut n: i64, a: &mut [f64], mut lda: i64, s: &mut [f64], u: &mut [f64], mut ldu: i64) -> i64 {
    cabe(a, lda, n); cabe(u, ldu, m.min(n));
    assert!(s.len() as i64 >= m.min(n));
    let (mut info, mut lwork, mut cuanto, mut ldvt) = (0, -1, 0.0, m);
    unsafe {
        llama!(dgesvd_(l!('S'), l!('O'), &mut m, &mut n, a.as_mut_ptr(), &mut lda, s.as_mut_ptr(), u.as_mut_ptr(), &mut ldu,
            std::ptr::null_mut(), &mut ldvt, &mut cuanto, &mut lwork, &mut info));
        if info != 0 { return info }
        lwork = cuanto.ceil() as i64;
        let mut work = vec![0.0; lwork.max(1) as usize];
        llama!(dgesvd_(l!('S'), l!('O'), &mut m, &mut n, a.as_mut_ptr(), &mut lda, s.as_mut_ptr(), u.as_mut_ptr(), &mut ldu,
            std::ptr::null_mut(), &mut ldvt, work.as_mut_ptr(), &mut lwork, &mut info));
    }
    info
}
/// Valores y vectores propios de una matriz simétrica: `a` recibe los vectores si jobz = 'V'.
pub fn dsyev(jobz: char, uplo: char, mut n: i64, a: &mut [f64], mut lda: i64, w: &mut [f64]) -> i64 {
    cabe(a, lda, n);
    assert!(w.len() as i64 >= n);
    let (mut info, mut lwork, mut cuanto) = (0, -1, 0.0);
    unsafe {
        llama!(dsyev_(l!(jobz), l!(uplo), &mut n, a.as_mut_ptr(), &mut lda, w.as_mut_ptr(), &mut cuanto, &mut lwork, &mut info));
        if info != 0 { return info }
        lwork = cuanto.ceil() as i64;
        let mut work = vec![0.0; lwork.max(1) as usize];
        llama!(dsyev_(l!(jobz), l!(uplo), &mut n, a.as_mut_ptr(), &mut lda, w.as_mut_ptr(), work.as_mut_ptr(), &mut lwork, &mut info));
    }
    info
}
/// Lo mismo con un espacio de trabajo de tamaño dado, que decide si LAPACK trabaja por bloques.
pub fn dsyev_lwork(jobz: char, uplo: char, mut n: i64, a: &mut [f64], mut lda: i64, w: &mut [f64], mut lwork: i64) -> i64 {
    cabe(a, lda, n);
    assert!(w.len() as i64 >= n && lwork >= (3 * n - 1).max(1));
    let (mut info, mut work) = (0, vec![0.0; lwork as usize]);
    unsafe { llama!(dsyev_(l!(jobz), l!(uplo), &mut n, a.as_mut_ptr(), &mut lda, w.as_mut_ptr(), work.as_mut_ptr(), &mut lwork, &mut info)) };
    info
}
/// Valores y vectores propios de una matriz simétrica tridiagonal; range = 'A' (todos) o 'I' (del `il` al `iu`).
/// Devuelve cuántos encontró, los valores (n) y los vectores (uno por columna de Fortran, `ldz` = n), e `info`.
pub fn dstevr_v(range: char, mut n: i64, d: &mut [f64], e: &mut [f64], mut il: i64, mut iu: i64, mut abstol: f64) -> (i64, Vec<f64>, Vec<f64>, i64) {
    assert!(n >= 1 && d.len() as i64 >= n && e.len() as i64 >= n - 1);
    let k = n as usize;
    // Con 'I', solo los vectores pedidos, como en Praat (con k × k, 55 125 muestras piden 24 GB); una columna de más por si acaso.
    let columnas = if range == 'I' { (iu - il + 2).clamp(1, n) as usize } else { k };
    let (mut w, mut z, mut isuppz, mut work, mut iwork) = (vec![0.0; k], vec![0.0; k * columnas], vec![0i64; 2 * k], vec![0.0; 20 * k], vec![0i64; 10 * k]);
    let (mut lwork, mut liwork, mut vl, mut vu, mut m, mut info, mut ldz) = (20 * n, 10 * n, 0.0, 0.0, 0, 0, n);
    // LAPACK estropea `e` (n elementos), así que va una copia con sitio de sobra.
    let mut e = [e, &mut [0.0; 1]].concat();
    unsafe { llama!(dstevr_(l!('V'), l!(range), &mut n, d.as_mut_ptr(), e.as_mut_ptr(), &mut vl, &mut vu, &mut il, &mut iu, &mut abstol, &mut m,
        w.as_mut_ptr(), z.as_mut_ptr(), &mut ldz, isuppz.as_mut_ptr(), work.as_mut_ptr(), &mut lwork, iwork.as_mut_ptr(), &mut liwork, &mut info)) };
    (m, w, z, info)
}
/// Descomposición generalizada en valores singulares (jobu = jobv = 'N', jobq = 'Q') de `a` (m × n) y `b` (p × n), por columnas.
pub struct Ggsvd { pub k: i64, pub l: i64, pub alpha: Vec<f64>, pub beta: Vec<f64>, pub q: Vec<f64>, pub info: i64 }
pub fn dggsvd_q(mut m: i64, mut n: i64, mut p: i64, a: &mut [f64], b: &mut [f64]) -> Ggsvd {
    assert!(m >= 1 && n >= 1 && p >= 1);
    cabe(a, m, n); cabe(b, p, n);
    let c = n as usize;
    let mut r = Ggsvd { k: 0, l: 0, alpha: vec![0.0; c], beta: vec![0.0; c], q: vec![0.0; c * c], info: 0 };
    let (mut work, mut iwork) = (vec![0.0; ((3 * n).max(m).max(p) + n) as usize], vec![0i64; c]);
    let (mut lda, mut ldb, mut ldu, mut ldv, mut ldq, nada) = (m, p, m, p, n, std::ptr::null_mut());
    unsafe { llama!(dggsvd_(l!('N'), l!('N'), l!('Q'), &mut m, &mut n, &mut p, &mut r.k, &mut r.l, a.as_mut_ptr(), &mut lda, b.as_mut_ptr(), &mut ldb,
        r.alpha.as_mut_ptr(), r.beta.as_mut_ptr(), nada, &mut ldu, nada, &mut ldv, r.q.as_mut_ptr(), &mut ldq, work.as_mut_ptr(), iwork.as_mut_ptr(), &mut r.info)) };
    r
}
/// Valores propios (y vectores por la derecha si jobvr = 'V') de una matriz cualquiera.
#[allow(clippy::type_complexity)]
pub fn dgeev(jobvl: char, jobvr: char, mut n: i64, a: &mut [f64], mut lda: i64) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, i64) {
    cabe(a, lda, n);
    let k = n as usize;
    let (mut wr, mut wi, mut vl, mut vr) = (vec![0.0; k], vec![0.0; k], vec![0.0; k * k], vec![0.0; k * k]);
    let (mut info, mut lwork, mut cuanto, mut ld, mut ld2) = (0, -1, 0.0, n.max(1), n.max(1));
    unsafe {
        llama!(dgeev_(l!(jobvl), l!(jobvr), &mut n, a.as_mut_ptr(), &mut lda, wr.as_mut_ptr(), wi.as_mut_ptr(), vl.as_mut_ptr(), &mut ld,
            vr.as_mut_ptr(), &mut ld2, &mut cuanto, &mut lwork, &mut info));
        if info == 0 {
            lwork = cuanto.ceil() as i64;
            let mut work = vec![0.0; lwork.max(1) as usize];
            llama!(dgeev_(l!(jobvl), l!(jobvr), &mut n, a.as_mut_ptr(), &mut lda, wr.as_mut_ptr(), wi.as_mut_ptr(), vl.as_mut_ptr(), &mut ld,
                vr.as_mut_ptr(), &mut ld2, work.as_mut_ptr(), &mut lwork, &mut info));
        }
    }
    (wr, wi, vl, vr, info)
}
/// Valores propios (jobz implícito "E", "N") de una matriz de Hessenberg, para las raíces de polinomios.
pub fn dhseqr_en(mut n: i64, mut ilo: i64, mut ihi: i64, h: &mut [f64], mut ldh: i64, wr: &mut [f64], wi: &mut [f64]) -> i64 {
    cabe(h, ldh, n);
    assert!(wr.len() as i64 >= n && wi.len() as i64 >= n);
    let (mut info, mut lwork, mut cuanto, mut ldz, mut z) = (0, -1, 0.0, n.max(1), 0.0);
    unsafe {
        llama!(dhseqr_(l!('E'), l!('N'), &mut n, &mut ilo, &mut ihi, h.as_mut_ptr(), &mut ldh, wr.as_mut_ptr(), wi.as_mut_ptr(), &mut z, &mut ldz,
            &mut cuanto, &mut lwork, &mut info));
        if info != 0 { return info }
        lwork = cuanto.ceil() as i64;
        let mut work = vec![0.0; lwork.max(1) as usize];
        llama!(dhseqr_(l!('E'), l!('N'), &mut n, &mut ilo, &mut ihi, h.as_mut_ptr(), &mut ldh, wr.as_mut_ptr(), wi.as_mut_ptr(), &mut z, &mut ldz,
            work.as_mut_ptr(), &mut lwork, &mut info));
    }
    info
}
