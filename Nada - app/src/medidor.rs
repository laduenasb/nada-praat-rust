// Medidor de la melodía. Es el mismo de «prueba ciega/extraer.py» (suma armónica y camino de Viterbi), contrastado con otro medidor independiente (segunda.rs).
// Estado de cada centésima: 0 nada · 1 los dos coinciden (35 cents) · 2 coinciden a medias o es una nota tenue · 3 discrepan.
use crate::audio::{hilos, SR};
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::{sync::{atomic::{AtomicU32, Ordering}, Arc}};
const H: usize = 160; const W: usize = 1024; const NF: usize = 8192; const M: usize = 305;

pub fn hann(n: usize) -> Vec<f32> { (0..n).map(|i| (0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / (n - 1) as f64).cos()) as f32).collect() }
pub fn pct(v: &[f32], p: f64) -> f32 { if v.is_empty() { return 0.0 } let mut a = v.to_vec(); a.sort_by(f32::total_cmp); let k = p / 100.0 * (a.len() - 1) as f64; let i = k as usize; let j = (i + 1).min(a.len() - 1); a[i] + (a[j] - a[i]) * (k - i as f64) as f32 }
pub fn mediana(v: &[f32]) -> f32 { pct(v, 50.0) }
fn desv(v: &[f32]) -> f32 { let n = v.len() as f32; let m = v.iter().sum::<f32>() / n; (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / n).sqrt() }
fn rango(v: &[f32]) -> f32 { v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min) }
/// distancia con signo, plegada a la octava
pub fn pliega(c: f32) -> f32 { (c + 600.0).rem_euclid(1200.0) - 600.0 }

struct Espectro { f: Arc<dyn Fft<f32>>, n: usize, b: Vec<Complex<f32>>, e: Vec<Complex<f32>> }
impl Espectro {
    fn nuevo(n: usize) -> Self { let f = FftPlanner::new().plan_fft_forward(n); let l = f.get_inplace_scratch_len(); Self { f, n, b: vec![Complex::default(); n], e: vec![Complex::default(); l] } }
    fn mag(&mut self, it: impl Iterator<Item = f32>) -> Vec<f32> { self.b.fill(Complex::default()); for (z, v) in self.b.iter_mut().zip(it) { z.re = v } self.f.process_with_scratch(&mut self.b, &mut self.e); self.b[..=self.n / 2].iter().map(|z| z.norm()).collect() }
}

/// (altura en cents sobre Sa, si suena) de un trozo de hasta un par de minutos
fn curva(x: &[f32], sa: f64) -> (Vec<f32>, Vec<bool>) {
    let mut p = vec![0f32; W / 2]; p.extend_from_slice(x); p.extend(vec![0f32; W / 2]);
    let w = hann(W); let n = (p.len() - W).div_ceil(H); let mut es = Espectro::nuevo(NF); let bins = NF / 2 + 1;
    let g: Vec<f64> = (0..M).map(|i| sa * 0.7 * 2f64.powf(i as f64 / 120.0)).collect();
    let ix = |h: f64| -> Vec<usize> { g.iter().map(|q| ((q * h * NF as f64 / SR as f64).round() as usize).min(bins - 1)).collect() };
    let su: Vec<(f32, Vec<usize>)> = (0..8).map(|k| (0.84f32.powi(k), ix(k as f64 + 1.0))).collect(); let me: Vec<(f32, Vec<usize>)> = (0..8).map(|k| (0.5 * 0.84f32.powi(k), ix(k as f64 + 0.5))).collect();
    let mut s = vec![0f32; n * M]; let mut mags: Vec<Vec<f32>> = Vec::with_capacity(n);
    for t in 0..n {
        let m = es.mag(p[t * H..t * H + W].iter().zip(&w).map(|(a, b)| a * b)); let c: Vec<f32> = m.iter().map(|v| v.powf(0.6)).collect(); let r = &mut s[t * M..(t + 1) * M];
        for (a, i) in &su { for q in 0..M { r[q] += a * c[i[q]] } } for (a, i) in &me { for q in 0..M { r[q] -= a * c[i[q]] } }
        let mx = r.iter().cloned().fold(f32::MIN, f32::max) + 1e-9; for v in r.iter_mut() { *v /= mx } mags.push(m);
    }
    const J: usize = 35; let mut a: Vec<f32> = s[..M].to_vec(); let mut b = vec![0u16; n * M]; let mut na = vec![0f32; M];
    for t in 1..n { for j in 0..M { let (l, h) = (j.saturating_sub(J), (j + J).min(M - 1)); let (mut bv, mut bi) = (f32::MIN, l); for i in l..=h { let v = a[i] - 0.012 * i.abs_diff(j) as f32; if v > bv { bv = v; bi = i } } b[t * M + j] = bi as u16; na[j] = bv + s[t * M + j]; } std::mem::swap(&mut a, &mut na); }
    let mut k = vec![0usize; n]; k[n - 1] = (0..M).max_by(|&i, &j| a[i].total_cmp(&a[j])).unwrap(); for t in (1..n).rev() { k[t - 1] = b[t * M + k[t]] as usize }
    let mut ce: Vec<f32> = (0..n).map(|t| { let q = k[t].clamp(1, M - 2); let (a, c, d) = (s[t * M + q - 1], s[t * M + q], s[t * M + q + 1]); let of = ((a - d) / (2.0 * (a - 2.0 * c + d) - 1e-9)).clamp(-0.5, 0.5); (1200.0 * (0.7f64 * 2f64.powf((q as f64 + of as f64) / 120.0)).log2()) as f32 }).collect();
    let e0: Vec<f32> = (0..n).map(|t| armo(&mags[t], sa * 2f64.powf(ce[t] as f64 / 1200.0), NF, &[-2, 0, 2])).collect(); drop(mags);
    let el = |v: &[f32], i: i64| v[i.clamp(0, v.len() as i64 - 1) as usize];
    let m5: Vec<f32> = (0..n as i64).map(|i| { let mut z = [el(&ce, i - 2), el(&ce, i - 1), el(&ce, i), el(&ce, i + 1), el(&ce, i + 2)]; z.sort_by(f32::total_cmp); z[2] }).collect();
    ce = (0..n as i64).map(|i| 0.25 * el(&m5, i - 1) + 0.5 * el(&m5, i) + 0.25 * el(&m5, i + 1)).collect();
    let mut e: Vec<f32> = (0..n as i64).map(|i| (i - 2..=i + 2).map(|j| el(&e0, j)).sum::<f32>() / 5.0).collect();
    let p95 = pct(&e, 95.0) + 1e-12; for v in e.iter_mut() { *v /= p95 }
    let mut v: Vec<bool> = e.iter().map(|&q| q > 0.2239).collect(); for i in 1..n { if (ce[i] - ce[i - 1]).abs() > 65.0 { v[i] = false } }
    let son: Vec<f32> = (0..n).filter(|&i| v[i]).map(|i| ce[i]).collect(); if son.is_empty() { return (ce, v) } let med = mediana(&son);
    for i in 0..n { if v[i] && (ce[i] < med - 900.0 || ce[i] < -590.0) { v[i] = false } } // el bordón y el tambor grave que asoman al callar la melodía
    // un trozo clavado en una altura y flojo es la tanpura, no la melodía
    let mut j = vec![0usize]; for i in 1..n { if (ce[i] - ce[i - 1]).abs() > 45.0 { j.push(i) } } j.push(n); let mut fu = vec![false; n];
    for q in j.windows(2) { let (a1, b1) = (q[0], q[1]); if b1 - a1 < 4 { fu[a1..b1].fill(true); continue }
        let mut a2 = a1; while a2 < b1 { let b2 = b1.min(a2 + 25); let i = if b2 - a2 < 8 { a1.max(b2.saturating_sub(25)) } else { a2 }; let r = &ce[i..b2]; let l = r.len(); let m = r.iter().sum::<f32>() / l as f32; let z = m.rem_euclid(1200.0); let bo = [0.0, 1200.0, 702.0, 498.0].iter().any(|d| (z - d).abs() < 14.0);
            if mediana(&e[i..b2]) < if bo { 0.42 } else { 0.3 } { let re: Vec<f32> = r.iter().enumerate().map(|(u, c)| c - (r[0] + (r[l - 1] - r[0]) * u as f32 / (l.max(2) - 1) as f32)).collect(); if desv(&re) < if bo { 1.6 } else { 0.9 } { fu[i..b2].fill(true) } } a2 += 25; }
        if let (Some(p), Some(u)) = ((a1..b1).find(|&i| !fu[i]), (a1..b1).rev().find(|&i| !fu[i])) { fu[p..=u].fill(false) }
        if fu[a1..b1].iter().filter(|x| **x).count() as f32 > 0.6 * (b1 - a1) as f32 || (b1 - a1 >= 8 && rango(&ce[a1 + 2..b1 - 2]) < 8.0 && mediana(&e[a1..b1]) < 0.6) { fu[a1..b1].fill(true) } }
    for i in 0..n { if fu[i] { v[i] = false } }
    limpia(&mut v, false, 6); limpia(&mut v, true, 12);
    for (a, b) in tramos(&v) { if (desv(&ce[a..b]) < 2.0 && mediana(&e[a..b]) < 0.5) || (b - a < 25 && mediana(&e[a..b]) < 0.4) { v[a..b].fill(false) } }
    (ce, v)
}
fn armo(m: &[f32], f: f64, nf: usize, d: &[i64]) -> f32 { (1..9).map(|h| { let i = (f * h as f64 * nf as f64 / SR as f64).round() as i64; d.iter().map(|u| m[(i + u).clamp(0, m.len() as i64 - 1) as usize]).fold(0f32, f32::max).powi(2) }).sum::<f32>().sqrt() }
fn limpia(v: &mut [bool], val: bool, n: usize) { let mut i = 0; while i < v.len() { let mut j = i; while j < v.len() && v[j] == v[i] { j += 1 } if v[i] == val && j - i < n && i > 0 && j < v.len() { v[i..j].fill(!val) } i = j; } }
pub fn tramos(v: &[bool]) -> Vec<(usize, usize)> { let mut o = vec![]; let mut i = 0; while i < v.len() { if !v[i] { i += 1; continue } let a = i; while i < v.len() && v[i] { i += 1 } o.push((a, i)) } o }

/// La curva entera, por trozos de un minuto que se solapan, en varios hilos
fn nuestro(x: &[f32], sa: f64, av: &AtomicU32) -> (Vec<f32>, Vec<bool>) {
    let n = x.len() / H; let (t, b) = (6000usize, 500usize); let nt = n.div_ceil(t); let sig = AtomicU32::new(0); let res = std::sync::Mutex::new(vec![(vec![], vec![]); nt]);
    std::thread::scope(|s| for _ in 0..hilos().min(nt) { s.spawn(|| loop { let i = sig.fetch_add(1, Ordering::Relaxed) as usize; if i >= nt { break }
        let k = i * t; let a = k.saturating_sub(b); let z = (k + t + b).min(n); let (c, v) = curva(&x[a * H..z * H], sa); let m = (k + t).min(n); let f = |j: usize| (j - a).min(c.len() - 1);
        res.lock().unwrap()[i] = ((k..m).map(|j| c[f(j)]).collect::<Vec<f32>>(), (k..m).map(|j| v[f(j)]).collect::<Vec<bool>>()); av.store(15 + 45 * (i as u32 + 1) / nt as u32, Ordering::Relaxed); }); });
    let r = res.into_inner().unwrap(); (r.iter().flat_map(|q| q.0.clone()).collect(), r.iter().flat_map(|q| q.1.clone()).collect())
}

fn fuerza_cuadro(x: &[f32], c: f32, sa: f64, i: usize, w: &[f32], es: &mut Espectro) -> f32 {
    let a = i as i64 * H as i64 - 512; let m = es.mag((0..W).map(|u| { let z = a + u as i64; if z < 0 || z >= x.len() as i64 { 0.0 } else { x[z as usize] * w[u] } })); armo(&m, sa * 2f64.powf(c as f64 / 1200.0), 4096, &[-1, 0, 1])
}
fn fuerza(x: &[f32], c: &[f32], sa: f64) -> Vec<f32> {
    let n = c.len(); let w = hann(W); let mut o = vec![0f32; n]; let t = n / hilos() + 1;
    std::thread::scope(|s| for (k, q) in o.chunks_mut(t).enumerate() { let w = &w; s.spawn(move || { let mut es = Espectro::nuevo(4096); for (j, y) in q.iter_mut().enumerate() { let i = k * t + j; *y = fuerza_cuadro(x, c[i], sa, i, &w, &mut es); } }); }); o
}
fn quieto(c: &[f32], r: usize, tope: f32) -> Vec<bool> { let n = c.len(); (0..n).map(|i| rango(&c[i.saturating_sub(r)..(i + r + 1).min(n)]) < tope).collect() }

fn junta(c: &[f32], v: &[bool], p: &[f32], f: &[f32]) -> (Vec<u8>, Vec<f32>, f32) {
    let n = c.len(); let son: Vec<f32> = (0..n).filter(|&i| v[i]).map(|i| f[i]).collect(); let ref_ = if son.is_empty() { 1.0 } else { pct(&son, 95.0) + 1e-12 }; let fz: Vec<f32> = f.iter().map(|q| q / ref_).collect();
    let q = quieto(c, 10, 9.0); let mut es: Vec<u8> = (0..n).map(|i| if !v[i] { 0 } else { let d = (c[i] - p[i]).abs(); if d <= 35.0 { 1 } else if d.is_nan() || d <= 100.0 { 2 } else { 3 } }).collect();
    // notas que el filtro descarta y el segundo medidor también ve: punteadas, salvo que sean el bordón
    let z: Vec<bool> = (0..n).map(|i| !v[i] && (c[i] - p[i]).abs() <= 35.0 && fz[i] > 0.18 && !(fz[i] < 0.45 && q[i] && [0.0, 702.0, 498.0, 1088.0].iter().any(|b| pliega(c[i] - b).abs() < 15.0))).collect();
    for (a, b) in tramos(&z) { if b - a >= 8 { es[a..b].fill(2) } } (es, fz, ref_)
}

// Dos rampas opuestas delimitan un posible cambio espurio de registro.
// Exigir apoyo independiente en la octava de los extremos y conservar
// la afinación del camino principal. No convertir correcciones en firmes.
fn octavas_breves(c: &mut [f32], p: &[f32], es: &mut [u8]) -> Vec<usize> {
    let saltos: Vec<_> = c.windows(2).map(|w| (w[1] - w[0]).abs() > 65.0).collect();
    let mut cambios = Vec::new();
    for par in tramos(&saltos).windows(2) {
        let ((l, a), (b, r)) = (par[0], par[1]);
        if !(2..=80).contains(&(b - a)) || (c[l] - c[r]).abs() >= 250.0
            || !matches!(es[l], 1 | 2) || !matches!(es[r], 1 | 2) { continue }
        let delta = if c[l] > c[a] { 1200.0 } else { -1200.0 };
        if (c[l] - (c[a] + delta)).abs() > 200.0 || (c[r] - (c[b] + delta)).abs() > 200.0
            || rango(&c[a..=b]) > 300.0 { continue }
        let son = (a..=b).filter(|&i| es[i] != 0);
        let apoyo = son.clone().filter(|&i| (p[i] - (c[i] + delta)).abs() <= 50.0).count();
        if apoyo < 3 || 4 * apoyo < son.count() { continue }
        for i in a..=b {
            if es[i] == 0 { continue }
            c[i] += delta;
            es[i] = if (c[i] - p[i]).abs() > 100.0 { 3 } else { 2 };
            cambios.push(i);
        }
    }
    cambios
}

/// Octava leída por debajo: si la nota fuera de verdad la grave, sonarían también sus armónicos impares (3, 5 y 7).
/// Si faltan (16 dB menos que los pares) y las demás notas de los 3 s de alrededor están casi una octava más arriba, la nota es la de arriba.
/// Las dos condiciones hacen falta: la tanpura en Sa pone impares, y hay notas graves de verdad con impares débiles. Queda dudosa, nunca firme.
/// Ajustado con 111 vídeos frente a la curva de AUTRIM: casi todos los casos son de una voz de dhrupad.
const IMPAR: f32 = -16.0; const ARRIBA: f32 = 900.0; const PASO8: usize = 4;
fn octavas_graves(x: &[f32], c: &mut [f32], p: &[f32], es: &mut [u8], sa: f64) -> Vec<usize> {
    const V: usize = 960; let n = c.len(); let w = hann(V);
    let puntos: Vec<usize> = (5..n.saturating_sub(5)).step_by(PASO8).filter(|&i| es[i] == 1 && es[i - 3..i + 4].iter().all(|&e| e != 0) && i * H >= V / 2 && i * H + V / 2 <= x.len()).collect();
    if puntos.is_empty() { return vec![] }
    // energía de los armónicos siguiendo la altura dentro de la ventana, también en los deslizamientos
    let falta = |&i: &usize| -> f32 {
        let mut fase = 0f64; let mut z = [(0f64, 0f64); 8]; let k = (1..=7).take_while(|h| *h as f64 * sa * 2f64.powf(c[i] as f64 / 1200.0) < 3600.0).count();
        let f: Vec<f64> = (0..8).map(|j| { let y = c[(i + j).saturating_sub(3).min(n - 1)]; sa * 2f64.powf(if y.is_nan() { c[i] } else { y } as f64 / 1200.0) }).collect();
        for j in 0..V { let p = j as f64 / H as f64; let q = (p as usize).min(6); fase += (f[q] + (f[q + 1] - f[q]) * (p - q as f64).min(1.0)) / SR as f64; let y = (x[i * H - V / 2 + j] * w[j]) as f64;
            let (s1, c1) = (std::f64::consts::TAU * fase).sin_cos(); let (mut a, mut b) = (1f64, 0f64); for h in z.iter_mut().take(k + 1).skip(1) { let t = a * c1 - b * s1; b = a * s1 + b * c1; a = t; h.0 += y * a; h.1 += y * b } }
        let e = |hs: [usize; 3]| { let v: Vec<f64> = hs.iter().filter(|&&h| h <= k).map(|&h| z[h].0 * z[h].0 + z[h].1 * z[h].1).collect(); if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 } };
        (10.0 * ((e([3, 5, 7]) + 1e-12) / (e([2, 4, 6]) + 1e-12)).log10()) as f32 };
    let nh = hilos().min(puntos.len()).max(1); let d: Vec<f32> = std::thread::scope(|s| { let h: Vec<_> = puntos.chunks(puntos.len().div_ceil(nh)).map(|q| { let falta = &falta; s.spawn(move || q.iter().map(falta).collect::<Vec<f32>>()) }).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    let y: Vec<f32> = puntos.iter().map(|&i| c[i]).collect(); let med = |mut v: Vec<f32>| { v.sort_by(f32::total_cmp); v[v.len() / 2] };
    let mal: Vec<usize> = (0..puntos.len()).filter(|&k| { let i = puntos[k];
        let v: Vec<f32> = (k.saturating_sub(2)..(k + 3).min(d.len())).filter(|&q| puntos[q].abs_diff(i) <= 2 * PASO8 && !d[q].is_nan()).map(|q| d[q]).collect(); if v.len() < 3 || med(v) > IMPAR { return false }
        let o: Vec<f32> = (k.saturating_sub(300 / PASO8)..(k + 300 / PASO8 + 1).min(y.len())).filter(|&q| puntos[q].abs_diff(i) <= 300 && (y[q] - y[k]).abs() > 150.0).map(|q| y[q]).collect(); o.len() > 8 && med(o) - y[k] > ARRIBA }).map(|k| puntos[k]).collect();
    // cada punto vale por los cuadros que lo rodean; dos puntos cercanos de la misma nota arrastran lo que queda en medio
    let mut m = vec![false; n]; for (k, &i) in mal.iter().enumerate() { for q in i.saturating_sub(PASO8 / 2)..(i + PASO8 / 2 + 1).min(n) { m[q] = (c[q] - c[i]).abs() < 100.0 } if let Some(&j) = mal.get(k + 1) { if j - i <= 24 && (i..=j).all(|q| (c[q] - c[i]).abs() < 100.0) { m[i..=j].fill(true) } } }
    let r: Vec<usize> = (0..n).filter(|&i| m[i] && es[i] != 0 && (es[i] != 3 || (p[i] - c[i] - 1200.0).abs() <= 100.0)).collect(); // si el segundo medidor oye otra cosa, la discrepancia se conserva
    for &i in &r { c[i] += 1200.0; es[i] = 2 } r
}

/* ---- Sa ---- */
const WS: usize = 16384; const NS: usize = 65536; const DF: f64 = SR as f64 / NS as f64;
/// Lo que nunca calla entre dos instantes: percentil 25 del espectro, en logaritmo
fn bordon(x: &[f32], a: usize, b: usize, cuantos: usize) -> Vec<f32> {
    let b = b.min(x.len()); if b < a + WS + 1 { return vec![] } let w = hann(WS); let li = b - a - WS; let k = cuantos.min(li / (WS / 2) + 1).max(2); let mx = (1300.0 * 2.0 / DF) as usize;
    let ms: Vec<Vec<f32>> = { let r = std::sync::Mutex::new(vec![vec![]; k]); let s = AtomicU32::new(0); std::thread::scope(|t| for _ in 0..hilos().min(k) { t.spawn(|| { let mut es = Espectro::nuevo(NS); loop { let i = s.fetch_add(1, Ordering::Relaxed) as usize; if i >= k { break } let p = a + li * i / (k - 1); let mut m = es.mag(x[p..p + WS].iter().zip(&w).map(|(q, h)| q * h)); m.truncate(mx); r.lock().unwrap()[i] = m; } }); }); r.into_inner().unwrap() };
    (0..mx).map(|j| { let mut z: Vec<f32> = ms.iter().map(|m| m[j]).collect(); let q = z.len() / 4; *z.select_nth_unstable_by(q, f32::total_cmp).1 }).map(|v| (v + 1e-9).ln()).collect()
}
#[derive(Clone, Copy)] pub struct Cand { pub sa: f64, pub p: f64 }
/// Candidatos a Sa: la tanpura (picos permanentes), la melodía (dónde se posa y dónde termina las frases) y, si se conoce el raga, sus notas.
/// Sin el raga, Sa se confunde a veces con Ma, con Pa o con Ga: desde ellas la misma melodía también forma una escala.
/// Pesos ajustados con 111 grabaciones de AUTRIM (Sa leído de su curva), validados dejando fuera a cada intérprete.
pub fn busca_sa(x: &[f32], esc: &[i32], av: &AtomicU32) -> Vec<Cand> {
    let l = bordon(x, 0, x.len(), 260); if l.is_empty() { return vec![Cand { sa: 130.8, p: 0.0 }] } av.store(6, Ordering::Relaxed);
    let k = (25.0 / DF) as usize; let mut ac = vec![0f64; l.len() + 1]; for i in 0..l.len() { ac[i + 1] = ac[i] + l[i] as f64 } let q: Vec<f64> = (0..l.len()).map(|i| { let (a, b) = (i.saturating_sub(k), (i + k + 1).min(l.len())); (l[i] as f64 - (ac[b] - ac[a]) / (b - a) as f64).clamp(0.0, 3.0) }).collect();
    let en = |h: f64| { let a = (h * 2f64.powf(-8.0 / 1200.0) / DF) as usize; let b = ((h * 2f64.powf(8.0 / 1200.0) / DF) as usize + 2).min(q.len()); if a >= b { 0.0 } else { q[a..b].iter().cloned().fold(0.0, f64::max) } };
    let bo = |sa: f64| [(1.0, 1.0), (2.0, 1.0), (3.0, 0.5), (4.0, 1.0), (6.0, 0.3), (8.0, 0.7)].iter().map(|(h, p)| en(sa * h) * p).sum::<f64>();
    // la cuerda grave de Sa suena una octava por debajo: si `sa` es Sa, los 16 primeros armónicos de sa/2 están todos en el bordón
    let grave = |sa: f64| (1..=16).map(|k| en(sa * 0.5 * k as f64)).sum::<f64>() / 16.0;
    // melodía: seis trozos de 40 s, con una referencia cualquiera
    let r0 = 110.0; let nt = 6; let mut h = vec![0f64; 1200]; let mut fin = vec![0f64; 1200];
    let tr: Vec<(Vec<f32>, Vec<bool>)> = std::thread::scope(|s| { let hs: Vec<_> = (0..nt).map(|i| { let d = (40 * SR).min(x.len()); let a = (x.len() - d) * (i + 1) / (nt + 1); let y = &x[a..a + d]; s.spawn(move || curva(y, r0)) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    for (c, v) in &tr { let s = quieto(c, 7, 18.0); for i in 0..c.len() { if v[i] && s[i] { h[(c[i].rem_euclid(1200.0) as usize).min(1199)] += 1.0 } } for (a, b) in tramos(v) { if b - a > 40 { for i in b - 25..b - 5 { if s[i] { fin[(c[i].rem_euclid(1200.0) as usize).min(1199)] += 1.0 } } } } }
    let th = h.iter().sum::<f64>().max(1.0); let tf = fin.iter().sum::<f64>().max(1.0); let cerca = |h: &[f64], c: f64| (-30..=30).map(|d| h[((c as i64 + d).rem_euclid(1200)) as usize]).sum::<f64>();
    let mut r: Vec<Cand> = (0..600).map(|i| { let sa = 100.0 * 2f64.powf(i as f64 * 2.0 / 1200.0); let c = 1200.0 * (sa / r0).log2(); Cand { sa, p: 1.25 * bo(sa) + 4.75 * grave(sa) + 7.5 * cerca(&h, c) / th + 3.0 * cerca(&fin, c) / tf + 6.5 * (cerca(&h, c + 702.0) - cerca(&h, c + 498.0)) / th * if esc.is_empty() || esc.contains(&7) { 1.0 } else { 0.0 }
        + if esc.is_empty() { 0.0 } else { 19.5 * (0..1200).filter(|&i| esc.iter().any(|g| pliega(i as f32 - c as f32 - (g * 100) as f32).abs() < 40.0)).map(|i| h[i]).sum::<f64>() / th } } }).collect();
    r.sort_by(|a, b| b.p.total_cmp(&a.p)); let mut o: Vec<Cand> = vec![]; for c in r { if o.iter().all(|b| pliega((1200.0 * (c.sa / b.sa).log2()) as f32).abs() > 40.0) { o.push(c) } if o.len() == 5 { break } }
    // la octava: los candidatos nacen entre 100 y 200 Hz; si el centro del registro cantado cae por encima del Sa agudo, Sa está una octava más arriba
    let son: Vec<f32> = tr.iter().flat_map(|(c, v)| c.iter().zip(v).filter(|(_, v)| **v).map(|(c, _)| *c)).collect(); let centro = r0 * 2f64.powf((pct(&son, 10.0) + pct(&son, 90.0)) as f64 / 2400.0);
    for c in o.iter_mut() { c.sa = afina(&l, c.sa, 14.0).0; if !son.is_empty() && centro > 2.0 * c.sa { c.sa *= 2.0 } } av.store(12, Ordering::Relaxed); o
}
/// ajuste fino con los armónicos del bordón; devuelve (Sa, nitidez)
fn afina(l: &[f32], sa: f64, r: f64) -> (f64, f64) { let v = |f: f64| { let p = f / DF; let i = p as usize; if i + 1 >= l.len() { return -20.0 } l[i] as f64 * (1.0 - p.fract()) + l[i + 1] as f64 * p.fract() }; let n = r as i64; let s: Vec<f64> = (-n..=n).map(|c| { let s = sa * 2f64.powf(c as f64 / 1200.0); v(s) + v(2.0 * s) + v(4.0 * s) + 0.7 * v(8.0 * s) }).collect(); let k = (0..s.len()).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap(); let mut z = s.clone(); z.sort_by(f64::total_cmp); (sa * 2f64.powf((k as i64 - n) as f64 / 1200.0), s[k] - z[z.len() / 2]) }
/// Sa que sube o baja despacio: solo se admite si el cambio es claro, suave y supera 12 cents
fn deriva(x: &[f32], sa: f64) -> Vec<(f64, f64)> {
    let dur = x.len() / SR; if dur < 120 { return vec![] } let paso = (dur / 60).max(20); let mut o: Vec<(f64, f64)> = vec![];
    for t in (0..dur - 45).step_by(paso) { let l = bordon(x, t * SR, (t + 45) * SR, 40); if l.is_empty() { continue } let (s, z) = afina(&l, sa, 45.0); let c = 1200.0 * (s / sa).log2(); if z > 1.2 && c.abs() < 44.0 { o.push((t as f64 + 22.0, c)) } }
    if o.len() < 6 { return vec![] } let v: Vec<f64> = o.iter().map(|q| q.1).collect(); let n = v.len(); let s: Vec<f64> = (0..n).map(|i| { let mut z = v[i.saturating_sub(3)..(i + 4).min(n)].to_vec(); z.sort_by(f64::total_cmp); z[z.len() / 2] }).collect();
    let mut z = s.clone(); z.sort_by(f64::total_cmp); let salto = s.windows(2).map(|q| (q[1] - q[0]).abs()).fold(0.0, f64::max); if z[n * 9 / 10] - z[n / 10] < 12.0 || salto > 14.0 { return vec![] } o.iter().zip(s).map(|(a, b)| (a.0, b)).collect()
}

pub struct Medida { pub sa: f64, pub cand: Vec<Cand>, pub c: Vec<f32>, pub alt: Vec<f32>, pub contraste: Vec<f32>, pub rescatadas: usize, pub es: Vec<u8>, pub fz: Vec<f32>, pub deriva: Vec<(f64, f64)> }
pub fn mide(x: &[f32], sa: Option<f64>, esc: &[i32], av: &AtomicU32) -> Medida {
    av.store(3, Ordering::Relaxed); let solicitado = sa; let cand = match sa { Some(s) => vec![Cand { sa: s, p: 0.0 }], None => busca_sa(x, esc, av) }; let mut sa = cand[0].sa; let n = x.len() / H;
    let (mut c, mut v) = nuestro(x, sa, av);
    // si la melodía choca con el techo del rango, se mide una octava más arriba
    let son = v.iter().filter(|q| **q).count().max(1); if (0..n).filter(|&i| v[i] && c[i] > 2380.0).count() * 100 > son * 4 { sa *= 2.0; let r = nuestro(x, sa, av); c = r.0; v = r.1 }
    av.store(62, Ordering::Relaxed); let mut p = crate::segunda::mide(x, sa);
    av.store(90, Ordering::Relaxed); let f = fuerza(x, &c, sa); let (mut es, mut fz, referencia) = junta(&c, &v, &p, &f);
    let mut cambios = octavas_breves(&mut c, &p, &mut es);
    cambios.extend(octavas_graves(x, &mut c, &p, &mut es, sa));
    if !cambios.is_empty() {
        let w = hann(W);
        let mut fft = Espectro::nuevo(4096);
        for i in cambios {
            fz[i] = fuerza_cuadro(x, c[i], sa, i, &w, &mut fft) / referencia;
        }
    }
    // Separar el registro de búsqueda de la referencia elegida. El JSON
    // admite hasta +3200 cents. Si no cabe, conservar el registro anterior
    // en vez de saturar la curva o su contraste.
    if let Some(base) = solicitado {
        if sa != base && c.iter().chain(&p).all(|&y| y.is_nan() || y <= 2000.0) {
            for y in c.iter_mut().chain(&mut p) { *y += 1200.0 }
            sa = base;
        }
    }
    av.store(95, Ordering::Relaxed); let deriva = deriva(x, sa);
    let alt = (0..n).map(|i| if es[i] == 3 { p[i] } else { f32::NAN }).collect(); av.store(100, Ordering::Relaxed); Medida { sa, cand, c, alt, contraste:p, rescatadas: es.iter().zip(&v).filter(|(e,voiced)| **e==2 && !**voiced).count(), es, fz, deriva }
}
#[cfg(test)]
mod tests_estudio {
    use super::*;
    #[test]
    fn octava_exige_retorno_y_apoyo() {
        let mut c = [0.,300.,600.,900.,1200.,1201.,1202.,900.,600.,300.,0.];
        let mut e = [1;11];
        let p = c;
        assert!(octavas_breves(&mut c, &p, &mut e).is_empty());
        assert_eq!(octavas_breves(&mut c, &[0.;11], &mut e), [4,5,6]);
        assert_eq!(&c[4..7], &[0.,1.,2.]);
        assert_eq!(&e[4..7], &[2,2,2]);
        let mut sube = [0.,300.,600.,900.,1200.,1201.,1202.];
        assert!(octavas_breves(&mut sube, &[0.;7], &mut [1;7]).is_empty());
    }
    #[test]
    fn sa_dado_no_cambia_al_cantar_dos_octavas_arriba() {
        let x: Vec<_> = (0..2*SR).map(|i| (std::f64::consts::TAU * 560.0 * i as f64 / SR as f64).sin() as f32).collect();
        let m = mide(&x, Some(140.), &[], &AtomicU32::new(0));
        assert_eq!(m.sa, 140.);
        assert!((mediana(&m.c) - 2400.).abs() < 20.);
    }
    #[test]
    fn sa_manual_no_recorta_la_busqueda() {
        let x: Vec<_> = (0..4*SR).map(|i| {
            let hz = if i < 2*SR { 560. } else { 620. };
            let fase = std::f64::consts::TAU * hz * i as f64 / SR as f64;
            (1..=8).map(|h| 0.7f64.powi(h) * (fase * h as f64).sin()).sum::<f64>() as f32 * 0.35
        }).collect();
        let m = mide(&x, Some(140.), &[], &AtomicU32::new(0));
        assert_eq!(m.sa, 140.);
        let hz = m.sa * 2f64.powf(mediana(&m.c[210..390]) as f64 / 1200.);
        assert!((hz - 620.).abs() < 2.);
    }
    #[test]
    fn octava_grave_exige_contexto_y_falta_de_impares() {
        // nota de 280 Hz leída como 140 entre notas de 330: sube. La misma lectura con impares, o sin notas altas alrededor, no se toca
        let n=600; let tono=|f0:f64,h:&[usize]|->Vec<f64>{(0..n*H).map(|i|h.iter().map(|&k|(std::f64::consts::TAU*f0*k as f64*i as f64/SR as f64).sin()/k as f64).sum()).collect()};
        let (alta,grave,otra)=(tono(280.,&[1,2,3,4,5]),tono(140.,&[1,2,3,4,5,6,7]),tono(330.,&[1,2,3,4,5]));
        let prueba=|nota:&[f64],lejos:f32|{let x:Vec<f32>=(0..n*H).map(|i|(if (250*H..330*H).contains(&i){nota[i]}else{otra[i]}*0.3) as f32).collect();
            let mut c:Vec<f32>=(0..n).map(|i|if (250..330).contains(&i){0.}else{lejos}).collect();let p=vec![f32::NAN;n];let mut e=vec![1u8;n];e[291]=3;let q=octavas_graves(&x,&mut c,&p,&mut e,140.);assert_eq!(e[291],3);(q.len(),c[290],e[290],c[100])};
        let (k,c,e,l)=prueba(&alta,1484.);assert!(k>=60&&k<=90,"{k}");assert_eq!((c,e,l),(1200.,2,1484.));
        assert_eq!(prueba(&grave,1484.).0,0);assert_eq!(prueba(&alta,284.).0,0);
    }
    #[test]
    fn contraste_y_ausencias() {
        let (e,_,_)=junta(&[100.;6], &[true,true,true,true,true,false],
            &[135.,136.,200.,201.,f32::NAN,100.], &[1.;6]);
        assert_eq!(e,[1,2,2,3,2,0]);
    }
    #[test]
    fn huecos_no_inventan_cobertura() {
        let m=Medida{sa:140.,cand:vec![],c:vec![f32::NAN],alt:vec![f32::NAN],contraste:vec![f32::NAN],
            rescatadas:0,es:vec![0],fz:vec![0.],deriva:vec![]};
        let v=crate::doc::a_json(&m);
        assert_eq!(v["suena"].as_f64(),Some(0.0));
        assert_eq!(v["coinciden"].as_f64(),Some(0.0));
    }
}
