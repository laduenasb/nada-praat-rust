// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
//! external/whispercpp/vec.h, vec.cpp y simd-mappings.h: las cuentas sobre vectores (MIT, The ggml authors).
//!
//! Praat.exe para Windows está compilado para x86-64-v3, así que ggml toma las ramas de AVX2, FMA y F16C, y el compilador funde en una
//! sola operación los productos que se suman en la misma expresión (`mul_add`). El orden de las sumas parciales decide los últimos bits:
//! aquí es el mismo. Si el procesador no tiene esas instrucciones, `lisa` hace lo mismo sin ellas y da los mismos bits (véanse las pruebas).
use std::sync::OnceLock;

mod c { extern "C" { pub fn expf(x: f32) -> f32; pub fn tanhf(x: f32) -> f32; pub fn logf(x: f32) -> f32; pub fn sinf(x: f32) -> f32; pub fn cosf(x: f32) -> f32; pub fn log10f(x: f32) -> f32; pub fn powf(x: f32, y: f32) -> f32; } }
macro_rules! una { ($($f:ident)*) => { $(/// La de la biblioteca de C, que es también la de Praat.exe.
#[inline] pub fn $f(x: f32) -> f32 { unsafe { c::$f(x) } })* } }
una! { expf tanhf logf sinf cosf log10f }
#[inline] pub fn powf(x: f32, y: f32) -> f32 { unsafe { c::powf(x, y) } }

pub fn avx() -> bool {
    #[cfg(target_arch = "x86_64")] { return is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") && is_x86_feature_detected!("f16c") }
    #[allow(unreachable_code)] false
}
/// La misma función, compilada con AVX2, FMA y F16C cuando el procesador las tiene.
#[macro_export]
macro_rules! con_avx {
    ($($(#[$m:meta])* $v:vis fn $f:ident($($a:ident: $t:ty),* $(,)?) $(-> $r:ty)? $b:block)*) => { $(
        $(#[$m])* #[allow(clippy::too_many_arguments)]
        $v fn $f($($a: $t),*) $(-> $r)? {
            #[inline(always)] #[allow(clippy::too_many_arguments)] fn cuerpo($($a: $t),*) $(-> $r)? $b
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma,f16c")] #[allow(clippy::too_many_arguments)] unsafe fn rapida($($a: $t),*) $(-> $r)? { cuerpo($($a),*) }
                // SAFETY: se acaba de comprobar que el procesador las tiene.
                if $crate::ggml::nucleos::avx() { return unsafe { rapida($($a),*) } }
            }
            cuerpo($($a),*)
        }
    )* };
}

/// GGML_COMPUTE_FP16_TO_FP32
pub fn f16_a_f32_suelto(h: u16) -> f32 {
    let (s, e, m) = ((h as u32 & 0x8000) << 16, h as u32 >> 10 & 31, h as u32 & 1023);
    f32::from_bits(s | match (e, m) { (0, 0) => 0, (0, _) => { let k = m.leading_zeros() - 21; (113 - k) << 23 | (m << k & 1023) << 13 } (31, 0) => 0x7F80_0000, (31, _) => 0x7FC0_0000 | m << 13, _ => (e + 112) << 23 | m << 13 })
}
/// ggml_table_f32_f16
pub fn tabla_f16() -> &'static [f32; 65536] {
    static T: OnceLock<Box<[f32; 65536]>> = OnceLock::new();
    T.get_or_init(|| (0..65536u32).map(|i| f16_a_f32_suelto(i as u16)).collect::<Vec<_>>().try_into().unwrap())
}
#[inline] pub fn f16_a_f32(h: u16) -> f32 { tabla_f16()[h as usize] }
/// _cvtss_sh(x, 0): al más próximo y, en los empates, al par.
pub fn f32_a_f16(x: f32) -> u16 {
    let b = x.to_bits(); let s = (b >> 16 & 0x8000) as u16; let a = b & 0x7FFF_FFFF;
    if a > 0x7F80_0000 { return s | 0x7E00 | (a >> 13 & 0x3FF) as u16 }
    if a >= 0x477F_F000 { return s | 0x7C00 }
    let redondea = |m: u32, k: u32| { let (q, r, mitad) = (m >> k, m & ((1 << k) - 1), 1 << (k - 1)); q + (r > mitad || r == mitad && q & 1 == 1) as u32 };
    if a >= 0x3880_0000 { return s | (redondea(a - 0x3800_0000, 13)) as u16 }
    if a < 0x3300_0000 { return s }
    s | redondea(a & 0x7F_FFFF | 0x80_0000, 126 - (a >> 23)) as u16
}
/// ggml_cpu_fp32_to_fp16 y ggml_cpu_fp16_to_fp32
pub fn f32_a_f16_fila(x: &[f32], y: &mut [u16]) {
    #[cfg(target_arch = "x86_64")]
    if avx() { return unsafe { rapida::f32_a_f16_fila(x, y) } }
    for (y, x) in y.iter_mut().zip(x) { *y = f32_a_f16(*x) }
}
pub fn f16_a_f32_fila(x: &[u16], y: &mut [f32]) { let t = tabla_f16(); for (y, x) in y.iter_mut().zip(x) { *y = t[*x as usize] } }

/// ggml_vec_dot_f32
#[inline]
pub fn dot_f32(x: &[f32], y: &[f32]) -> f32 {
    #[cfg(target_arch = "x86_64")]
    if avx() { return unsafe { rapida::dot_f32(x, y) } }
    lisa::dot_f32(x, y)
}
/// ggml_vec_dot_f16
#[inline]
pub fn dot_f16(x: &[u16], y: &[u16]) -> f32 {
    #[cfg(target_arch = "x86_64")]
    if avx() { return unsafe { rapida::dot_f16(x, y) } }
    lisa::dot_f16(x, y)
}
/// ggml_vec_soft_max_f32: y = exp (x - max), y su suma.
pub fn soft_max(y: &mut [f32], x: &[f32], max: f32) -> f64 {
    #[cfg(target_arch = "x86_64")]
    if avx() { return unsafe { rapida::soft_max(y, x, max) } }
    lisa::soft_max(y, x, max)
}
con_avx! {
    /// ggml_vec_cvar_f32: y = x - media; devuelve la varianza.
    pub fn cvar(y: &mut [f32], x: &[f32], media: f32) -> f64 {
        let (n, mut suma) = (x.len(), 0f64);
        let np = n & !7;
        for (y, x) in y[..np].chunks_exact_mut(8).zip(x.chunks_exact(8)) {
            let mut v = [0f32; 8];
            for k in 0..8 { v[k] = x[k] - media; y[k] = v[k]; v[k] *= v[k] }
            suma += suma8b(&v) as f64;
        }
        for i in np..n { let mut v = x[i] - media; y[i] = v; v *= v; suma += v as f64 }
        suma / n as f64
    }
    /// ggml_vec_scale_f32
    pub fn escala(y: &mut [f32], v: f32) { for y in y { *y *= v } }
    /// ggml_vec_leaky_relu_f32
    pub fn leaky_relu(y: &mut [f32], x: &[f32], ns: f32) { for (y, &x) in y.iter_mut().zip(x) { *y = ns.mul_add(if x < 0.0 { x } else { 0.0 }, if x > 0.0 { x } else { 0.0 }) } }
}
/// Las sumas de los 8 trozos de vec.cpp: _mm_movehl_ps y _mm_movehdup_ps.
#[inline(always)]
fn suma8b(v: &[f32; 8]) -> f32 { let t = [v[4] + v[0], v[5] + v[1], v[6] + v[2], v[7] + v[3]]; (t[0] + t[2]) + (t[1] + t[3]) }
/// ggml_vec_sum_f32
pub fn suma(x: &[f32]) -> f32 { let mut s = 0f64; for x in x { s += *x as f64 } s as f32 }
/// ggml_vec_max_f32
pub fn maximo(x: &[f32]) -> f32 { let mut m = f32::NEG_INFINITY; for &x in x { m = if m > x { m } else { x } } m }

/// ggml_vec_gelu_f32, con su tabla de números de 16 bits.
pub fn gelu(y: &mut [f32], x: &[f32]) {
    static T: OnceLock<Vec<u16>> = OnceLock::new();
    let t = T.get_or_init(|| (0..65536u32).map(|i| {
        let x = f16_a_f32_suelto(i as u16);
        f32_a_f16(0.5 * x * (1.0 + tanhf(0.797_884_56_f32 * x * (0.044715f32 * x).mul_add(x, 1.0))))
    }).collect());
    for (y, &x) in y.iter_mut().zip(x) { *y = if x <= -10.0 { 0.0 } else if x >= 10.0 { x } else { f16_a_f32(t[f32_a_f16(x) as usize]) } }
}

/// Sin instrucciones especiales.
pub mod lisa {
    use super::*;
    /// GGML_F32x8_REDUCE con cuatro registros.
    #[inline(always)]
    fn reduce(mut s: [[f32; 8]; 4]) -> f32 {
        for k in 0..8 { s[0][k] += s[2][k]; s[1][k] += s[3][k]; s[0][k] += s[1][k] }
        let t = [s[0][0] + s[0][4], s[0][1] + s[0][5], s[0][2] + s[0][6], s[0][3] + s[0][7]];
        (t[0] + t[1]) + (t[2] + t[3])
    }
    pub fn dot_f32(x: &[f32], y: &[f32]) -> f32 {
        let (n, mut s) = (x.len(), [[0f32; 8]; 4]); let np = n & !31;
        for i in (0..np).step_by(32) { for j in 0..4 { for k in 0..8 { s[j][k] = x[i + 8 * j + k].mul_add(y[i + 8 * j + k], s[j][k]) } } }
        let mut r = reduce(s);
        for i in np..n { r = x[i].mul_add(y[i], r) }
        r
    }
    pub fn dot_f16(x: &[u16], y: &[u16]) -> f32 {
        let (n, mut s) = (x.len(), [[0f32; 8]; 4]); let np = n & !31;
        for i in (0..np).step_by(32) { for j in 0..4 { for k in 0..8 { s[j][k] = f16_a_f32(x[i + 8 * j + k]).mul_add(f16_a_f32(y[i + 8 * j + k]), s[j][k]) } } }
        let mut r = reduce(s) as f64;
        for i in np..n { r += (f16_a_f32(x[i]) * f16_a_f32(y[i])) as f64 }
        r as f32
    }
    /// ggml_v_expf, un número.
    #[inline(always)]
    pub fn v_expf(x: f32) -> f32 {
        let f = f32::from_bits;
        let r = 12582912f32;
        let z = x.mul_add(f(0x3FB8AA3B), r);
        let n = z - r;
        let b = (-n).mul_add(f(0x35BFBE8E), (-n).mul_add(f(0x3F317200), x));
        let e = z.to_bits() << 23;
        let k = f(e.wrapping_add(1f32.to_bits()));
        let u = b * b;
        let j = f(0x3C072010).mul_add(b, f(0x3D2B9F17)).mul_add(u, f(0x3E2AAF33).mul_add(b, f(0x3EFFFEDB))).mul_add(u, f(0x3F7FFFF6) * b);
        if !(n.abs() > 126.0) { return k.mul_add(j, k) }
        let g = if n <= 0.0 { 0x82000000u32 } else { 0 };
        let s1 = f(g.wrapping_add(0x7f000000)); let s2 = f(e.wrapping_sub(g));
        if n.abs() > 192.0 { s1 * s1 } else { s2.mul_add(j, s2) * s1 }
    }
    pub fn soft_max(y: &mut [f32], x: &[f32], max: f32) -> f64 {
        let (n, mut suma) = (x.len(), 0f64); let np = n & !7;
        for i in (0..np).step_by(8) { let v: [f32; 8] = std::array::from_fn(|k| v_expf(x[i + k] - max)); y[i..i + 8].copy_from_slice(&v); suma += suma8b(&v) as f64 }
        for i in np..n { let v = expf(x[i] - max); suma += v as f64; y[i] = v }
        suma
    }
}

/// Con AVX2, FMA y F16C, como en Praat.exe.
#[cfg(target_arch = "x86_64")]
mod rapida {
    use std::arch::x86_64::*;
    #[target_feature(enable = "avx2,fma")]
    unsafe fn reduce(s: [__m256; 4]) -> f32 {
        let x = _mm256_add_ps(_mm256_add_ps(s[0], s[2]), _mm256_add_ps(s[1], s[3]));
        let t0 = _mm_add_ps(_mm256_castps256_ps128(x), _mm256_extractf128_ps(x, 1));
        let t1 = _mm_hadd_ps(t0, t0);
        _mm_cvtss_f32(_mm_hadd_ps(t1, t1))
    }
    #[target_feature(enable = "avx2,fma")]
    pub unsafe fn dot_f32(x: &[f32], y: &[f32]) -> f32 {
        let n = x.len(); assert!(y.len() >= n); let np = n & !31;
        let (x, y) = (x.as_ptr(), y.as_ptr());
        let mut s = [_mm256_setzero_ps(); 4];
        let mut i = 0;
        while i < np { for j in 0..4 { s[j] = _mm256_fmadd_ps(_mm256_loadu_ps(x.add(i + 8 * j)), _mm256_loadu_ps(y.add(i + 8 * j)), s[j]) } i += 32 }
        let mut r = reduce(s);
        for i in np..n { r = (*x.add(i)).mul_add(*y.add(i), r) }
        r
    }
    #[target_feature(enable = "avx2,fma,f16c")]
    pub unsafe fn dot_f16(x: &[u16], y: &[u16]) -> f32 {
        let n = x.len(); assert!(y.len() >= n); let np = n & !31;
        let (px, py) = (x.as_ptr(), y.as_ptr());
        let mut s = [_mm256_setzero_ps(); 4];
        let mut i = 0;
        while i < np { for j in 0..4 { s[j] = _mm256_fmadd_ps(_mm256_cvtph_ps(_mm_loadu_si128(px.add(i + 8 * j) as _)), _mm256_cvtph_ps(_mm_loadu_si128(py.add(i + 8 * j) as _)), s[j]) } i += 32 }
        let mut r = reduce(s) as f64;
        for i in np..n { r += (super::f16_a_f32(x[i]) * super::f16_a_f32(y[i])) as f64 }
        r as f32
    }
    #[target_feature(enable = "avx,f16c")]
    pub unsafe fn f32_a_f16_fila(x: &[f32], y: &mut [u16]) {
        let n = x.len().min(y.len()); let np = n & !7;
        for i in (0..np).step_by(8) { _mm_storeu_si128(y.as_mut_ptr().add(i) as _, _mm256_cvtps_ph(_mm256_loadu_ps(x.as_ptr().add(i)), 0)) }
        for i in np..n { y[i] = super::f32_a_f16(x[i]) }
    }
    /// ggml_v_expf
    #[target_feature(enable = "avx2,fma")]
    unsafe fn v_expf(x: __m256) -> __m256 {
        let f = |b: u32| _mm256_set1_ps(f32::from_bits(b));
        let r = _mm256_set1_ps(12582912.0);
        let z = _mm256_fmadd_ps(x, f(0x3FB8AA3B), r);
        let n = _mm256_sub_ps(z, r);
        let b = _mm256_fnmadd_ps(n, f(0x35BFBE8E), _mm256_fnmadd_ps(n, f(0x3F317200), x));
        let e = _mm256_slli_epi32(_mm256_castps_si256(z), 23);
        let k = _mm256_castsi256_ps(_mm256_add_epi32(e, _mm256_castps_si256(_mm256_set1_ps(1.0))));
        let abs = _mm256_andnot_ps(_mm256_set1_ps(-0.0), n);
        let c = _mm256_cmp_ps(abs, _mm256_set1_ps(126.0), _CMP_GT_OQ);
        let u = _mm256_mul_ps(b, b);
        let j = _mm256_fmadd_ps(_mm256_fmadd_ps(_mm256_fmadd_ps(f(0x3C072010), b, f(0x3D2B9F17)), u, _mm256_fmadd_ps(f(0x3E2AAF33), b, f(0x3EFFFEDB))), u, _mm256_mul_ps(f(0x3F7FFFF6), b));
        if _mm256_movemask_ps(c) == 0 { return _mm256_fmadd_ps(j, k, k) }
        let g = _mm256_and_si256(_mm256_castps_si256(_mm256_cmp_ps(n, _mm256_setzero_ps(), _CMP_LE_OQ)), _mm256_set1_epi32(0x82000000u32 as i32));
        let s1 = _mm256_castsi256_ps(_mm256_add_epi32(g, _mm256_set1_epi32(0x7f000000)));
        let s2 = _mm256_castsi256_ps(_mm256_sub_epi32(e, g));
        let d = _mm256_cmp_ps(abs, _mm256_set1_ps(192.0), _CMP_GT_OQ);
        _mm256_or_ps(_mm256_and_ps(d, _mm256_mul_ps(s1, s1)), _mm256_andnot_ps(d,
            _mm256_or_ps(_mm256_and_ps(c, _mm256_mul_ps(_mm256_fmadd_ps(s2, j, s2), s1)), _mm256_andnot_ps(c, _mm256_fmadd_ps(k, j, k)))))
    }
    #[target_feature(enable = "avx2,fma")]
    pub unsafe fn soft_max(y: &mut [f32], x: &[f32], max: f32) -> f64 {
        let (n, mut suma) = (x.len(), 0f64); assert!(y.len() >= n); let np = n & !7;
        for i in (0..np).step_by(8) {
            let val = v_expf(_mm256_sub_ps(_mm256_loadu_ps(x.as_ptr().add(i)), _mm256_set1_ps(max)));
            _mm256_storeu_ps(y.as_mut_ptr().add(i), val);
            let mut v = _mm_add_ps(_mm256_extractf128_ps(val, 1), _mm256_castps256_ps128(val));
            v = _mm_add_ps(v, _mm_movehl_ps(v, v));
            v = _mm_add_ss(v, _mm_movehdup_ps(v));
            suma += _mm_cvtss_f32(v) as f64;
        }
        for i in np..n { let v = super::expf(x[i] - max); suma += v as f64; y[i] = v }
        suma
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// 0x1.xxxp±n de C.
    fn hex(m: &str, e: i32) -> u32 { let f = u64::from_str_radix(m, 16).unwrap() as f64 / 16f64.powi(m.len() as i32); ((1.0 + f) * 2f64.powi(e)) as f32 as u32 as u32 * 0 + (((1.0 + f) * 2f64.powi(e)) as f32).to_bits() }
    #[test]
    fn constantes() {
        for (m, e, b) in [("715476", 0, 0x3FB8AA3B), ("7f7d1c", -20, 0x35BFBE8E), ("62e4", -1, 0x3F317200), ("0e4020", -7, 0x3C072010), ("573e2e", -5, 0x3D2B9F17), ("555e66", -3, 0x3E2AAF33), ("fffdb6", -2, 0x3EFFFEDB), ("ffffec", -1, 0x3F7FFFF6)] { assert_eq!(hex(m, e), b, "{m}") }
    }
    #[test]
    fn iguales_con_y_sin_avx() {
        let mut s = 1u64; let mut azar = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
        for i in 0..65536u32 { let x = f16_a_f32_suelto(i as u16); if x.is_nan() { continue } assert_eq!(f32_a_f16(x), i as u16); }
        if !avx() { return }
        for n in (0..400).chain([5000]) {
            let x: Vec<f32> = (0..n).map(|_| (azar() % 200001) as f32 / 1234.5 - 81.0).collect(); let y: Vec<f32> = x.iter().map(|_| (azar() % 20001) as f32 / 9999.7 - 1.0).collect();
            assert_eq!(dot_f32(&x, &y).to_bits(), lisa::dot_f32(&x, &y).to_bits());
            let raros: Vec<f32> = (0..n).map(|_| f32::from_bits(azar() as u32)).map(|x| if x.is_nan() { 0.0 } else { x }).collect();
            let (mut a, mut b) = (vec![0; n], vec![0; n]);
            for v in [&x, &y, &raros] { f32_a_f16_fila(v, &mut a); for (b, v) in b.iter_mut().zip(v) { *b = f32_a_f16(*v) } assert_eq!(a, b); }
            f32_a_f16_fila(&x, &mut a); f32_a_f16_fila(&y, &mut b);
            assert_eq!(dot_f16(&a, &b).to_bits(), lisa::dot_f16(&a, &b).to_bits());
            let (mut p, mut q) = (vec![0f32; n], vec![0f32; n]);
            for v in [&x, &y] { let v: Vec<f32> = v.iter().map(|x| x * 3.0).collect(); let m = maximo(&v); assert_eq!(soft_max(&mut p, &v, m), lisa::soft_max(&mut q, &v, m)); assert_eq!(p, q); }
        }
    }
}
