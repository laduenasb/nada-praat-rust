// Segunda opinión sobre la altura: suma de subarmónicos, escrita a partir del método publicado por D. J. Hermes
// («Measurement of pitch by subharmonic summation», J. Acoust. Soc. Am. 83, 1988). No contiene código de PRAAT.
// Es distinta del medidor principal: ventanas más cortas, solo los picos del espectro, eje logarítmico, sensibilidad del oído y hasta 15 armónicos por debajo de un techo.
use crate::audio::{hilos, SR};
use rustfft::{num_complex::Complex, FftPlanner};
use std::sync::atomic::{AtomicU32, Ordering};
const H: usize = 160; const NF: usize = 4096; const OCT: usize = 96; const ARM: usize = 15;

/// Tres ventanas (32, 48 y 64 ms): la corta sigue los deslizamientos y la larga separa mejor los graves.
const VENTANAS: [usize; 3] = [512, 768, 1024]; const BAJA: f32 = 0.84; const SALTO: f32 = 0.25; const PASO: f32 = 0.006; const PICO: usize = 5;
/// Calla si las tres ventanas no coinciden en DUDA cents, si la altura explica menos de FUERZA del espectro, o si la onda no se repite a ese ritmo
/// (autocorrelación menor que PERIODO). Ajustado con 10 vídeos y comprobado con los demás; ver LEEME.
const DUDA: f32 = 50.0; const FUERZA: f32 = 0.03; const PERIODO: f32 = 0.3;

/// Altura en cents sobre Sa de los cuadros a..b, con una ventana de `l` muestras
fn pista(x: &[f32], sa: f64, a: usize, b: usize, l: usize) -> Vec<(f32, f32)> {
    let f0 = sa * 0.7; let m = (OCT as f64 * (4.1f64 / 0.7).log2()) as usize + 1; let tot = (OCT as f64 * (1250f64.max(sa * 5.33) / f0).log2()) as usize; let n = b - a;
    let w: Vec<f32> = (0..l).map(|i| 0.54 - 0.46 * (2.0 * std::f32::consts::PI * i as f32 / (l - 1) as f32).cos()).collect();
    let des: Vec<usize> = (1..=ARM).map(|k| ((k as f64).log2() * OCT as f64).round() as usize).collect(); let pes: Vec<f32> = (0..ARM).map(|k| BAJA.powi(k as i32)).collect();
    // cada punto del eje logarítmico: bin, fracción y sensibilidad del oído, que cae hacia los graves
    let eje: Vec<(usize, f32, f32)> = (0..tot).map(|j| { let f = f0 * 2f64.powf(j as f64 / OCT as f64); let p = f * NF as f64 / SR as f64; (p as usize, p.fract() as f32, (0.5 + (3.0 * (f / 75.0).log2()).atan() / std::f64::consts::PI) as f32) }).collect();
    let fft = FftPlanner::new().plan_fft_forward(NF); let mut e = vec![Complex::default(); fft.get_inplace_scratch_len()]; let mut z = vec![Complex::<f32>::default(); NF]; let nb = eje.last().map(|j| j.0 + 3).unwrap_or(3);
    let mut s = vec![0f32; n * m]; let mut mudo = vec![false; n]; let mut masa = vec![0f32; n];
    for t in 0..n {
        let c = ((a + t) * H) as i64 - (l / 2) as i64; z.fill(Complex::default());
        for i in 0..l { let k = c + i as i64; if k >= 0 && (k as usize) < x.len() { z[i].re = x[k as usize] * w[i] } }
        fft.process_with_scratch(&mut z, &mut e); let g: Vec<f32> = z[..nb].iter().map(|v| v.norm()).collect();
        let mut pi = vec![0f32; nb]; for i in 1..nb - 1 { if g[i] > g[i - 1] && g[i] >= g[i + 1] { let (u, v) = (i.saturating_sub(PICO), (i + PICO + 1).min(nb)); pi[u..v].copy_from_slice(&g[u..v]) } }
        let p: Vec<f32> = eje.iter().map(|(i, f, o)| (pi[*i] * (1.0 - f) + pi[*i + 1] * f) * o).collect(); let r = &mut s[t * m..(t + 1) * m];
        for (d, c) in des.iter().zip(&pes) { for j in 0..m { if j + d < tot { r[j] += c * p[j + d] } else { break } } }
        let mx = r.iter().cloned().fold(0f32, f32::max); masa[t] = mx / p.iter().sum::<f32>().max(1e-9); if mx < 1e-6 { mudo[t] = true } else { for v in r.iter_mut() { *v /= mx } }
    }
    // camino: moverse cuesta según la distancia; un salto cualquiera tiene un coste fijo
    let mut ac = s[..m].to_vec(); let mut de = vec![0u16; n * m]; let mut nu = vec![0f32; m];
    for t in 1..n {
        let (g, gv) = ac.iter().enumerate().fold((0, f32::MIN), |o, (i, v)| if *v > o.1 { (i, *v) } else { o }); let mut iz: Vec<(f32, usize)> = Vec::with_capacity(m); let mut o = (f32::MIN, 0);
        for j in 0..m { o.0 -= PASO; if ac[j] > o.0 { o = (ac[j], j) } iz.push(o) } let mut o = (f32::MIN, 0);
        for j in (0..m).rev() { o.0 -= PASO; if ac[j] > o.0 { o = (ac[j], j) } let mut k = if o.0 > iz[j].0 { o } else { iz[j] }; if gv - SALTO > k.0 { k = (gv - SALTO, g) } de[t * m + j] = k.1 as u16; nu[j] = k.0 + s[t * m + j] }
        let b0 = nu.iter().cloned().fold(f32::MIN, f32::max); for v in nu.iter_mut() { *v -= b0 } std::mem::swap(&mut ac, &mut nu);
    }
    let mut j = (0..m).max_by(|&i, &k| ac[i].total_cmp(&ac[k])).unwrap(); let mut y = vec![(f32::NAN, 0f32); n];
    for t in (0..n).rev() { if !mudo[t] { let r = &s[t * m..(t + 1) * m]; let k = j; let (u, c, d) = if j > 0 && j + 1 < m { (r[j - 1], r[j], r[j + 1]) } else { (0.0, 0.0, 0.0) }; let h = u - 2.0 * c + d; let of = if h < -1e-9 { ((u - d) / (2.0 * h)).clamp(-0.5, 0.5) } else { 0.0 }; y[t] = ((1200.0 * (0.7f64.log2() + (k as f64 + of as f64) / OCT as f64)) as f32, masa[t] * r[j]) } j = de[t * m + j] as usize }
    y
}

/// Borra las alturas a cuyo ritmo no se repite la onda. Autocorrelación dividida por la de la ventana, como propuso P. Boersma
/// («Accurate short-term analysis of the fundamental frequency…», IFA Proceedings 17, 1993). Mira el tiempo, no el espectro: falla en sitios distintos.
fn periodica(x: &[f32], sa: f64, a: usize, mut c: Vec<f32>) -> Vec<f32> {
    const L: usize = 1024; let mut pl = FftPlanner::new(); let (ida, vuelta) = (pl.plan_fft_forward(NF), pl.plan_fft_inverse(NF)); let mut e = vec![Complex::default(); ida.get_inplace_scratch_len().max(vuelta.get_inplace_scratch_len())]; let mut z = vec![Complex::<f32>::default(); NF];
    let mut auto = |f: &[f32]| -> Vec<f32> { z.fill(Complex::default()); for (q, v) in z.iter_mut().zip(f) { q.re = *v } ida.process_with_scratch(&mut z, &mut e); for q in z.iter_mut() { *q = Complex::new(q.norm_sqr(), 0.0) } vuelta.process_with_scratch(&mut z, &mut e); let o = z[0].re.max(1e-12); z[..L].iter().map(|q| q.re / o).collect() };
    let w = crate::medidor::hann(L); let rw = auto(&w); let mut f = vec![0f32; L];
    for (t, y) in c.iter_mut().enumerate() { if y.is_nan() { continue }
        let i0 = ((a + t) * H) as i64 - (L / 2) as i64; for (i, v) in f.iter_mut().enumerate() { let k = i0 + i as i64; *v = if k >= 0 && (k as usize) < x.len() { x[k as usize] } else { 0.0 } }
        let m = f.iter().sum::<f32>() / L as f32; for (v, h) in f.iter_mut().zip(&w) { *v = (*v - m) * h } let r = auto(&f);
        let p = (SR as f64 / (sa * 2f64.powf(*y as f64 / 1200.0))).clamp(2.0, L as f64 * 0.7); let (i, g) = (p as usize, p.fract() as f32); let v = |k: usize| r[k] / rw[k].max(0.05);
        if (i - 1..=i + 1).map(|k| v(k) * (1.0 - g) + v(k + 1) * g).fold(f32::MIN, f32::max) < PERIODO { *y = f32::NAN } }
    c
}
fn junta(y: [(f32, f32); 3]) -> f32 {
    let mut c = y.map(|v| v.0); let mut f = y.map(|v| v.1); if c.iter().any(|v| v.is_nan()) { return f32::NAN }
    c.sort_by(f32::total_cmp); f.sort_by(f32::total_cmp); if c[2] - c[0] > DUDA || f[1] < FUERZA { f32::NAN } else { c[1] }
}
/// Mediana de las tres ventanas, por trozos solapados y en varios hilos
pub fn mide(x: &[f32], sa: f64) -> Vec<f32> {
    let n = x.len() / H; if n == 0 { return vec![] } let (t, b) = (3000usize, 200usize); let nt = n.div_ceil(t); let sig = AtomicU32::new(0); let res = std::sync::Mutex::new(vec![vec![]; nt]);
    std::thread::scope(|s| for _ in 0..hilos().min(nt) { s.spawn(|| loop { let i = sig.fetch_add(1, Ordering::Relaxed) as usize; if i >= nt { break }
        let k = i * t; let a = k.saturating_sub(b); let f = (k + t + b).min(n); let m = (k + t).min(n); let ys: Vec<Vec<(f32, f32)>> = VENTANAS.iter().map(|l| pista(x, sa, a, f, *l)).collect();
        let r = (k..m).map(|j| junta([ys[0][j - a], ys[1][j - a], ys[2][j - a]])).collect::<Vec<f32>>(); let r = periodica(x, sa, k, r); res.lock().unwrap()[i] = r; }); });
    res.into_inner().unwrap().concat()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Escalera de tonos con ocho armónicos, del registro grave al más agudo: cada escalón a menos de 20 cents
    #[test]
    fn escalera_de_tonos() {
        for sa in [90.0, 110.0, 139.0, 220.0, 311.0, 349.0, 440.0] { let notas = [-500.0, 0.0, 386.0, 702.0, 1200.0, 1902.0, 2300.0]; let l = SR * 6 / 10; let mut fase = 0.0;
            let x: Vec<f32> = (0..l * notas.len()).map(|i| { fase += sa * 2f64.powf(notas[i / l] / 1200.0) / SR as f64; (1..=8).map(|h| (2.0 * std::f64::consts::PI * fase * h as f64).sin() * 0.7f64.powi(h)).sum::<f64>() as f32 * 0.25 }).collect();
            let p = mide(&x, sa); assert_eq!(p.len(), x.len() / H);
            for (k, c) in notas.iter().enumerate() { let q = &p[k * 60 + 10..k * 60 + 50]; let b = q.iter().filter(|y| (**y as f64 - c).abs() < 20.0).count();
                // por debajo de unos 100 Hz puede callar, pero no dar otra nota
                if sa * 2f64.powf(c / 1200.0) < 100.0 { assert!(q.iter().all(|y| y.is_nan() || (*y as f64 - c).abs() < 35.0)); continue } assert!(b >= 38, "Sa {sa}, nota {c}: {b} de 40, {:?}", &q[..6]) } }
    }
    #[test]
    fn el_ruido_no_tiene_altura() { let mut q = 1u32; let x: Vec<f32> = (0..SR * 4).map(|_| { q = q.wrapping_mul(1664525).wrapping_add(1013904223); (q >> 8) as f32 / 8388608.0 - 1.0 }).collect(); let p = mide(&x, 139.0); assert!(p.iter().filter(|v| !v.is_nan()).count() * 20 < p.len()) }
    #[test]
    fn silencio_sin_altura() { assert!(mide(&vec![0.0; SR], 139.0).iter().all(|v| v.is_nan())); assert!(mide(&[], 139.0).is_empty()) }
}
