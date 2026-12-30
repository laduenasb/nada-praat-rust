// Segunda opinión sobre la altura: suma de subarmónicos, escrita a partir del método publicado por D. J. Hermes
// («Measurement of pitch by subharmonic summation», J. Acoust. Soc. Am. 83, 1988). No contiene código de PRAAT.
// Es distinta del medidor principal: ventanas más cortas, solo los picos del espectro, eje logarítmico, sensibilidad del oído y hasta 15 armónicos por debajo de un techo.
use crate::audio::{hilos, SR};
use rustfft::{num_complex::Complex, FftPlanner};
use std::sync::atomic::{AtomicU32, Ordering};
const H: usize = 160; const NF: usize = 4096; const OCT: usize = 96; const ARM: usize = 15;

struct Aj { ventanas: Vec<usize>, techo: f64, baja: f32, salto: f32, paso: f32, pico: usize }
fn aj(sa: f64) -> Aj {
    let v: Vec<f64> = std::env::var("NADA_SEG").ok().map(|t| t.split(',').map(|q| q.parse().unwrap()).collect()).unwrap_or(vec![32.0, 48.0, 64.0, 1250.0, 0.84, 0.25, 0.006, 5.0]);
    Aj { ventanas: v[..3].iter().filter(|q| **q > 0.0).map(|q| (q * SR as f64 / 1000.0) as usize).collect(), techo: v[3].max(sa * 4.1 * 1.3), baja: v[4] as f32, salto: v[5] as f32, paso: v[6] as f32, pico: v[7] as usize }
}

/// Altura en cents sobre Sa de los cuadros a..b, con una ventana de `l` muestras
fn pista(x: &[f32], sa: f64, a: usize, b: usize, l: usize, q: &Aj) -> Vec<f32> {
    let f0 = sa * 0.7; let m = (OCT as f64 * (4.1f64 / 0.7).log2()) as usize + 1; let tot = (OCT as f64 * (q.techo / f0).log2()) as usize; let n = b - a;
    let w: Vec<f32> = (0..l).map(|i| 0.54 - 0.46 * (2.0 * std::f32::consts::PI * i as f32 / (l - 1) as f32).cos()).collect();
    let des: Vec<usize> = (1..=ARM).map(|k| ((k as f64).log2() * OCT as f64).round() as usize).collect(); let pes: Vec<f32> = (0..ARM).map(|k| q.baja.powi(k as i32)).collect();
    // cada punto del eje logarítmico: bin, fracción y sensibilidad del oído, que cae hacia los graves
    let eje: Vec<(usize, f32, f32)> = (0..tot).map(|j| { let f = f0 * 2f64.powf(j as f64 / OCT as f64); let p = f * NF as f64 / SR as f64; (p as usize, p.fract() as f32, (0.5 + (3.0 * (f / 75.0).log2()).atan() / std::f64::consts::PI) as f32) }).collect();
    let fft = FftPlanner::new().plan_fft_forward(NF); let mut e = vec![Complex::default(); fft.get_inplace_scratch_len()]; let mut z = vec![Complex::<f32>::default(); NF]; let nb = eje.last().map(|j| j.0 + 3).unwrap_or(3);
    let mut s = vec![0f32; n * m]; let mut mudo = vec![false; n];
    for t in 0..n {
        let c = ((a + t) * H) as i64 - (l / 2) as i64; z.fill(Complex::default());
        for i in 0..l { let k = c + i as i64; if k >= 0 && (k as usize) < x.len() { z[i].re = x[k as usize] * w[i] } }
        fft.process_with_scratch(&mut z, &mut e); let g: Vec<f32> = z[..nb].iter().map(|v| v.norm()).collect();
        let mut pi = vec![0f32; nb]; for i in 1..nb - 1 { if g[i] > g[i - 1] && g[i] >= g[i + 1] { let (u, v) = (i.saturating_sub(q.pico), (i + q.pico + 1).min(nb)); pi[u..v].copy_from_slice(&g[u..v]) } }
        let p: Vec<f32> = eje.iter().map(|(i, f, o)| (pi[*i] * (1.0 - f) + pi[*i + 1] * f) * o).collect(); let r = &mut s[t * m..(t + 1) * m];
        for (d, c) in des.iter().zip(&pes) { for j in 0..m { if j + d < tot { r[j] += c * p[j + d] } else { break } } }
        let mx = r.iter().cloned().fold(0f32, f32::max); if mx < 1e-6 { mudo[t] = true } else { for v in r.iter_mut() { *v /= mx } }
    }
    // camino: moverse cuesta según la distancia; un salto cualquiera tiene un coste fijo
    let mut ac = s[..m].to_vec(); let mut de = vec![0u16; n * m]; let mut nu = vec![0f32; m];
    for t in 1..n {
        let (g, gv) = ac.iter().enumerate().fold((0, f32::MIN), |o, (i, v)| if *v > o.1 { (i, *v) } else { o }); let mut iz: Vec<(f32, usize)> = Vec::with_capacity(m); let mut o = (f32::MIN, 0);
        for j in 0..m { o.0 -= q.paso; if ac[j] > o.0 { o = (ac[j], j) } iz.push(o) } let mut o = (f32::MIN, 0);
        for j in (0..m).rev() { o.0 -= q.paso; if ac[j] > o.0 { o = (ac[j], j) } let mut k = if o.0 > iz[j].0 { o } else { iz[j] }; if gv - q.salto > k.0 { k = (gv - q.salto, g) } de[t * m + j] = k.1 as u16; nu[j] = k.0 + s[t * m + j] }
        let b0 = nu.iter().cloned().fold(f32::MIN, f32::max); for v in nu.iter_mut() { *v -= b0 } std::mem::swap(&mut ac, &mut nu);
    }
    let mut j = (0..m).max_by(|&i, &k| ac[i].total_cmp(&ac[k])).unwrap(); let mut y = vec![f32::NAN; n];
    for t in (0..n).rev() { if !mudo[t] { let r = &s[t * m..(t + 1) * m]; let k = j.clamp(1, m - 2); let (u, c, d) = (r[k - 1], r[k], r[k + 1]); let h = u - 2.0 * c + d; let of = if h < -1e-9 { ((u - d) / (2.0 * h)).clamp(-0.5, 0.5) } else { 0.0 }; y[t] = (1200.0 * (0.7f64.log2() + (k as f64 + of as f64) / OCT as f64)) as f32 } j = de[t * m + j] as usize }
    y
}

/// Mediana de varias ventanas, por trozos solapados y en varios hilos
pub fn mide(x: &[f32], sa: f64) -> Vec<f32> {
    let n = x.len() / H; if n == 0 { return vec![] } let q = aj(sa); let (t, b) = (3000usize, 200usize); let nt = n.div_ceil(t); let sig = AtomicU32::new(0); let res = std::sync::Mutex::new(vec![vec![]; nt]);
    std::thread::scope(|s| for _ in 0..hilos().min(nt) { s.spawn(|| loop { let i = sig.fetch_add(1, Ordering::Relaxed) as usize; if i >= nt { break }
        let k = i * t; let a = k.saturating_sub(b); let f = (k + t + b).min(n); let m = (k + t).min(n); let ys: Vec<Vec<f32>> = q.ventanas.iter().map(|l| pista(x, sa, a, f, *l, &q)).collect();
        let r: Vec<f32> = (k..m).map(|j| { let mut z: Vec<f32> = ys.iter().map(|y| y[j - a]).filter(|v| !v.is_nan()).collect(); z.sort_by(f32::total_cmp); match z.len() { 0 => f32::NAN, n if n % 2 == 1 => z[n / 2], n => (z[n / 2 - 1] + z[n / 2]) / 2.0 } }).collect(); res.lock().unwrap()[i] = r; }); });
    res.into_inner().unwrap().concat()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Escalera de tonos con ocho armónicos, del registro grave al más agudo: cada escalón a menos de 20 cents
    #[test]
    fn escalera_de_tonos() {
        for sa in [90.0, 139.0, 220.0, 311.0, 349.0, 440.0] { let notas = [-500.0, 0.0, 386.0, 702.0, 1200.0, 1902.0, 2300.0]; let l = SR * 6 / 10; let mut fase = 0.0;
            let x: Vec<f32> = (0..l * notas.len()).map(|i| { fase += sa * 2f64.powf(notas[i / l] / 1200.0) / SR as f64; (1..=8).map(|h| (2.0 * std::f64::consts::PI * fase * h as f64).sin() * 0.7f64.powi(h)).sum::<f64>() as f32 * 0.25 }).collect();
            let p = mide(&x, sa); assert_eq!(p.len(), x.len() / H);
            for (k, c) in notas.iter().enumerate() { let q = &p[k * 60 + 10..k * 60 + 50]; let b = q.iter().filter(|y| (**y as f64 - c).abs() < 20.0).count(); assert!(b >= 38, "Sa {sa}, nota {c}: {b} de 40, {:?}", &q[..6]) } }
    }
    #[test]
    fn silencio_sin_altura() { assert!(mide(&vec![0.0; SR], 139.0).iter().all(|v| v.is_nan())); assert!(mide(&[], 139.0).is_empty()) }
}
