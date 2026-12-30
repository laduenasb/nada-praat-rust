//! Medidas con las definiciones, los tiempos de cuadro y los valores habituales en fonética, para que sus números se puedan comparar uno a uno con los de PRAAT.
//! Código propio. Fuentes: P. Boersma (1993), «Accurate short-term analysis of the fundamental frequency…», IFA Proceedings 17; Childers (1978) para Burg;
//! Hillenbrand y Houde (1996) para CPPS; y las páginas del manual de PRAAT que describen cada medida. Los detalles que el manual calla se fijaron comparando resultados.
use crate::voz::paralelo;
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::{f64::consts::PI, sync::Arc};
type C = Complex<f64>;
const NAN: f64 = f64::NAN;

/// Serie de valores en t0 + i·dt. NaN: sin valor.
#[derive(Clone, Debug, Default)]
pub struct Serie { pub t0: f64, pub dt: f64, pub v: Vec<f64>, pub r: Vec<f64> }
impl Serie {
    /// Valor en t: interpolado entre dos cuadros con valor, o el del más cercano si solo él lo tiene
    pub fn en(&self, t: f64) -> f64 {
        let p = (t - self.t0) / self.dt; let i = p.floor(); let g = |k: f64| if k < 0.0 { NAN } else { self.v.get(k as usize).copied().unwrap_or(NAN) };
        let (a, b, f) = (g(i), g(i + 1.0), p - i); if a.is_nan() || b.is_nan() { if f < 0.5 { a } else { b } } else { a + (b - a) * f }
    }
}
/// Cuadros de duración `ventana` repartidos con simetría dentro del sonido: (cuántos, centro del primero)
fn reparte(dur: f64, ventana: f64, dt: f64) -> (usize, f64) {
    if dur < ventana * (1.0 - 1e-12) { return (0, 0.0) } let n = ((dur - ventana) / dt + 1e-9).floor() as usize + 1; (n, dur / 2.0 - (n - 1) as f64 * dt / 2.0)
}
struct Trans { n: usize, ida: Arc<dyn Fft<f64>>, vuelta: Arc<dyn Fft<f64>> }
impl Trans { fn nueva(n: usize) -> Self { let mut p = FftPlanner::new(); Trans { n, ida: p.plan_fft_forward(n), vuelta: p.plan_fft_inverse(n) } }
    fn auto(&self, x: impl Iterator<Item = f64>) -> Vec<f64> { let mut b: Vec<C> = x.map(|v| C::new(v, 0.0)).collect(); b.resize(self.n, C::default()); self.ida.process(&mut b); for z in &mut b { *z = C::new(z.norm_sqr(), 0.0) } self.vuelta.process(&mut b); b.iter().map(|z| z.re / self.n as f64).collect() } }
/// Multiplica el espectro del sonido entero por g(Hz). `margen`: ceros añadidos para que un extremo no se cuele en el otro
fn filtra(x: &[f64], fs: f64, margen: usize, g: impl Fn(f64) -> f64) -> Vec<f64> {
    let n = (x.len() + 2 * margen).next_power_of_two(); let t = Trans::nueva(n); let mut b = vec![C::default(); n]; for (z, v) in b[margen..].iter_mut().zip(x) { z.re = *v } t.ida.process(&mut b);
    for (k, z) in b.iter_mut().enumerate() { *z *= g(k.min(n - k) as f64 * fs / n as f64) / n as f64 } t.vuelta.process(&mut b); b[margen..margen + x.len()].iter().map(|z| z.re).collect()
}
/// Interpolación sinc con ventana de Hann de `prof` muestras a cada lado
fn sinc(y: impl Fn(usize) -> f64, n: usize, x: f64, prof: usize) -> f64 {
    if n == 0 { return NAN } if x <= 0.0 { return y(0) } if x >= (n - 1) as f64 { return y(n - 1) } let i = x.floor() as usize; let f = x - i as f64; if f < 1e-12 { return y(i) }
    let p = prof.min(i + 1).min(n - 1 - i); if p < 1 { return y(x.round() as usize) } if p == 1 { return y(i) + f * (y(i + 1) - y(i)) }
    let (iz, de) = (i + 1 - p, i + p); let (wi, wd) = (x - iz as f64 + 1.0, de as f64 - x + 1.0); let s = (PI * f).sin(); let mut o = 0.0;
    for k in iz..=i { let d = x - k as f64; let sg = if (i - k) % 2 == 0 { 1.0 } else { -1.0 }; o += y(k) * sg * s / (PI * d) * (0.5 + 0.5 * (PI * d / wi).cos()) }
    for k in i + 1..=de { let d = k as f64 - x; let sg = if (k - i - 1) % 2 == 0 { 1.0 } else { -1.0 }; o += y(k) * sg * s / (PI * d) * (0.5 + 0.5 * (PI * d / wd).cos()) } o
}
/// Máximo de una función en [a, b] por sección áurea
fn cima(f: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> (f64, f64) {
    const G: f64 = 0.618_033_988_749_894_9; let (mut c, mut d) = (b - G * (b - a), a + G * (b - a)); let (mut u, mut v) = (f(c), f(d));
    while b - a > 1e-7 { if u > v { b = d; d = c; v = u; c = b - G * (b - a); u = f(c) } else { a = c; c = d; u = v; d = a + G * (b - a); v = f(d) } } let x = (a + b) / 2.0; (x, f(x))
}

/* ---- altura ---- */
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Metodo { Auto, Cruzada }
/// Ajustes de la altura, con los nombres del artículo de 1993
#[derive(Clone, Copy, Debug)]
pub struct Altura { pub metodo: Metodo, pub suelo: f64, pub techo: f64, pub dt: f64, pub periodos: f64, pub candidatos: usize, pub silencio: f64, pub sonoridad: f64, pub octava: f64, pub salto: f64, pub cambio: f64, pub filtro: f64 }
impl Altura {
    pub fn auto(suelo: f64, techo: f64) -> Self { Altura { metodo: Metodo::Auto, suelo, techo, dt: 0.0, periodos: 3.0, candidatos: 15, silencio: 0.03, sonoridad: 0.45, octava: 0.01, salto: 0.35, cambio: 0.14, filtro: 0.0 } }
    pub fn cruzada(suelo: f64, techo: f64) -> Self { Altura { metodo: Metodo::Cruzada, periodos: 1.0, ..Self::auto(suelo, techo) } }
    /// Filtrada: antes se atenúan los agudos con una campana que vale 0,03 en el techo
    pub fn filtrada(self) -> Self { Altura { silencio: 0.09, sonoridad: 0.5, octava: 0.055, filtro: 0.03, ..self } }
}
#[derive(Clone, Copy)] struct Cand { f: f64, r: f64 }
pub fn altura(x: &[f64], fs: f64, a: &Altura) -> Serie {
    let filtrado; let x = if a.filtro > 0.0 { filtrado = filtra(x, fs, 0, |f| (a.filtro.ln() * (f / a.techo).powi(2)).exp()); &filtrado[..] } else { x };
    let techo = a.techo.min(fs / 2.0); let largo = a.periodos / a.suelo; let dt = if a.dt > 0.0 { a.dt } else { largo / 4.0 };
    let per = (fs / a.suelo) as usize; let mitad = ((largo * fs) as usize / 2).saturating_sub(1); let nv = 2 * mitad; let dur = x.len() as f64 / fs;
    let extra = if a.metodo == Metodo::Cruzada { 1.0 / a.suelo } else { 0.0 }; let (n, t0) = reparte(dur, largo + extra, dt); let nada = Serie { t0, dt, v: vec![NAN; n], r: vec![0.0; n] }; if n == 0 || nv < 4 { return nada }
    let media = x.iter().sum::<f64>() / x.len() as f64; let pico = x.iter().map(|v| (v - media).abs()).fold(0.0, f64::max); if pico == 0.0 { return nada }
    let ret = ((nv as f64 / a.periodos) as usize + 2).min(nv); // mayor retardo que se busca
    let tope = if a.metodo == Metodo::Auto { nv / 2 } else { nv }; let w: Vec<f64> = (1..=nv).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / (nv + 1) as f64).cos()).collect();
    let t = Trans::nueva((nv + tope + 1).next_power_of_two()); let ww = if a.metodo == Metodo::Auto { t.auto(w.iter().copied()) } else { vec![] };
    let cuadro = |i: usize| -> (f64, Vec<Cand>) {
        let iz = ((t0 + i as f64 * dt) * fs - 0.5).floor() as i64; let de = iz + 1; let mi = |j: i64| x[j.clamp(0, x.len() as i64 - 1) as usize]; let p = per as i64;
        let m = (de - p..=iz + p).map(mi).sum::<f64>() / (2 * p) as f64; let q = (per / 2 + 1) as i64;
        let (r, local): (Vec<f64>, f64) = if a.metodo == Metodo::Auto {
            let y: Vec<f64> = (0..nv).map(|j| (mi(de - mitad as i64 + j as i64) - m) * w[j]).collect(); let l = (mitad as i64 - q..mitad as i64 + q).filter_map(|j| y.get(j as usize)).map(|v| v.abs()).fold(0.0, f64::max);
            let ac = t.auto(y.into_iter()); if ac[0] <= 0.0 { return (0.0, vec![]) } ((0..=tope).map(|k| ac[k] * ww[0] / (ac[0] * ww[k])).collect(), l)
        } else {
            // dos tramos de igual largo, el segundo desplazado; cada uno con su propia energía
            let (al, am) = ((1.0 / a.suelo * fs) as i64, nv as i64); let lapso = al + am; let ini = (de - lapso / 2).max(0); let rm = (x.len() as i64 - ini - am).min(al.max(0)).max(0) as usize; if rm < 2 { return (0.0, vec![]) }
            let y: Vec<f64> = (0..am + rm as i64).map(|j| mi(ini + j) - m).collect(); let am = am as usize; let l = (de - q..=iz + q).map(|j| (mi(j) - m).abs()).fold(0.0, f64::max);
            let e0 = y[..am].iter().map(|v| v * v).sum::<f64>(); let mut e = e0; if e0 <= 0.0 { return (0.0, vec![]) } let mut r = vec![0.0; rm + 1]; r[0] = 1.0;
            for k in 1..=rm { e += y[k + am - 1].powi(2) - y[k - 1].powi(2); let s = (0..am).map(|j| y[j] * y[j + k]).sum::<f64>(); r[k] = if e > 0.0 { s / (e0 * e).sqrt() } else { 0.0 } } (r, l)
        };
        let nr = r.len(); let sim = |c: f64, prof: usize| { let o = nr as i64 - 1; sinc(|k| r[(k as i64 - o).unsigned_abs() as usize], 2 * nr - 1, c + o as f64, prof) }; let mut c: Vec<(usize, Cand, f64)> = vec![];
        for k in 2..ret.min(nr - 1) { if !(r[k] > 0.5 * a.sonoridad && r[k] > r[k - 1] && r[k] >= r[k + 1]) { continue }
            let d = 0.5 * (r[k + 1] - r[k - 1]); let l = k as f64 + d / (2.0 * r[k] - r[k - 1] - r[k + 1]); let mut s = sim(l, 30); if s > 1.0 { s = 1.0 / s } let f = fs / l; let val = s - a.octava * (a.suelo / f).log2();
            if c.len() < a.candidatos - 1 { c.push((k, Cand { f, r: s }, val)) } else { let q = (0..c.len()).min_by(|&u, &v| c[u].2.total_cmp(&c[v].2)).unwrap(); if val > c[q].2 { c[q] = (k, Cand { f, r: s }, val) } } }
        let o = c.into_iter().map(|(k, v, _)| { let (l, mut s) = cima(|u| sim(u, if v.f > 0.3 * fs { 700 } else { 70 }), k as f64 - 1.0, k as f64 + 1.0); if s > 1.0 { s = 1.0 / s } Cand { f: fs / l, r: s } }).collect(); ((local / pico).min(1.0), o)
    };
    let cu = paralelo(n, cuadro); let k = 0.01 / dt;
    // el camino más conveniente: fuerza de cada candidato menos el coste de saltar y de pasar de sonoro a sordo
    let est: Vec<Vec<(f64, f64, f64)>> = cu.iter().map(|(i, c)| { let sordo = a.sonoridad + if a.silencio > 0.0 { (2.0 - i / a.silencio * (1.0 + a.sonoridad)).max(0.0) } else { 0.0 };
        std::iter::once((0.0, 0.0, sordo)).chain(c.iter().map(|c| if c.f <= techo { (c.f, c.r, c.r - a.octava * (techo / c.f).log2()) } else { (0.0, 0.0, sordo) })).collect() }).collect();
    let mut acum: Vec<f64> = est[0].iter().map(|e| e.2).collect(); let mut de: Vec<Vec<usize>> = vec![vec![0; acum.len()]];
    for i in 1..n { let (u, v) = (&est[i - 1], &est[i]); let (mut na, mut nd) = (vec![], vec![]);
        for q in v { let (mut m, mut mj) = (f64::NEG_INFINITY, 0); for (j, p) in u.iter().enumerate() { let co = match (p.0 > 0.0, q.0 > 0.0) { (false, false) => 0.0, (true, true) => a.salto * k * (p.0 / q.0).log2().abs(), _ => a.cambio * k }; let z = acum[j] - co; if z > m { m = z; mj = j } } na.push(m + q.2); nd.push(mj) }
        acum = na; de.push(nd) }
    let mut j = 0; for q in 1..acum.len() { if acum[q] > acum[j] { j = q } } let mut s = nada; for i in (0..n).rev() { let e = est[i][j]; if e.0 > 0.0 { s.v[i] = e.0; s.r[i] = e.1 } j = de[i][j] } s
}
/// Armónicos frente a ruido, en dB. −200 donde no hay voz
pub fn armonicidad(x: &[f64], fs: f64, metodo: Metodo, suelo: f64, dt: f64, silencio: f64, periodos: f64) -> Serie {
    let mut s = altura(x, fs, &Altura { metodo, suelo, techo: fs / 2.0, dt, periodos, candidatos: 15, silencio, sonoridad: 0.0, octava: 0.0, salto: 0.0, cambio: 0.0, filtro: 0.0 });
    s.v = s.v.iter().zip(&s.r).map(|(f, r)| if f.is_nan() { -200.0 } else if *r <= 1e-15 { -150.0 } else if *r > 1.0 - 1e-15 { 150.0 } else { 10.0 * (r / (1.0 - r)).log10() }).collect(); s
}

/* ---- intensidad ---- */
fn bessel0(x: f64) -> f64 { let (mut s, mut t) = (1.0, 1.0); for k in 1..60 { t *= x * x / (4 * k * k) as f64; s += t; if t < s * 1e-17 { break } } s }
/// dB sobre 2·10⁻⁵, si la muestra 1,0 valiera un pascal. Ventana de Kaiser, sin la media local
pub fn intensidad(x: &[f64], fs: f64, suelo: f64, dt: f64) -> Serie {
    let dt = if dt > 0.0 { dt } else { 0.8 / suelo }; let largo = 6.4 / suelo; let m = (largo / 2.0 * fs) as i64; let w: Vec<f64> = (-m..=m).map(|i| { let q = i as f64 / fs / (largo / 2.0); bessel0((2.0 * PI * PI + 0.5) * (1.0 - q * q).max(0.0).sqrt()) }).collect();
    let (n, t0) = reparte(x.len() as f64 / fs, largo, dt);
    let v = paralelo(n, |i| { let c = ((t0 + i as f64 * dt) * fs - 0.5).round() as i64; let (a, b) = ((c - m).max(0), (c + m).min(x.len() as i64 - 1)); let y = &x[a as usize..=b as usize]; let u = &w[(a - c + m) as usize..]; let me = y.iter().sum::<f64>() / y.len() as f64;
        let (mut s, mut z) = (0.0, 0.0); for (v, w) in y.iter().zip(u) { s += (v - me).powi(2) * w; z += w } let p = s / z / 4e-10; if p < 1e-30 { -300.0 } else { 10.0 * p.log10() } }); Serie { t0, dt, v, r: vec![] }
}

/* ---- formantes ---- */
/// Cambia la frecuencia de muestreo; si baja, quita antes lo que ya no cabe
pub fn remuestrea(x: &[f64], fs: f64, nueva: f64) -> Vec<f64> {
    if (fs - nueva).abs() < 1e-6 { return x.to_vec() } let k = nueva / fs; let y = if k < 1.0 { filtra(x, fs, 1000, |f| if f < nueva / 2.0 { 1.0 } else { 0.0 }) } else { x.to_vec() };
    let dur = x.len() as f64 / fs; let n = (dur * nueva).round().max(1.0) as usize; let t0 = (dur - (n - 1) as f64 / nueva) / 2.0; paralelo(n, |i| sinc(|j| y[j], y.len(), (t0 + i as f64 / nueva) * fs - 0.5, 50))
}
fn realza(x: &mut [f64], fs: f64, desde: f64) { let a = (-2.0 * PI * desde / fs).exp(); for i in (1..x.len()).rev() { x[i] -= a * x[i - 1] } }
/// Coeficientes de predicción por el método de Burg: x[t] ≈ Σ a[k]·x[t−1−k]
fn burg(x: &[f64], p: usize) -> Vec<f64> {
    let (mut f, mut b) = (x[..x.len() - 1].to_vec(), x[1..].to_vec()); let mut a: Vec<f64> = vec![];
    for i in 0..p { let l = f.len(); let (mut nu, mut de) = (0.0, 0.0); for j in 0..l { nu += f[j] * b[j]; de += f[j] * f[j] + b[j] * b[j] } if de <= 0.0 { return vec![] } let k = 2.0 * nu / de;
        let v = a.clone(); for j in 0..i { a[j] = v[j] - k * v[i - 1 - j] } a.push(k); if i + 1 == p { break }
        for j in 0..l - 1 { let (u, w) = (f[j], b[j]); f[j] = u - k * w; b[j] = b[j + 1] - k * f[j + 1]; } f.pop(); b.pop(); } a
}
/// Raíces de zᵖ − Σ a[k]·zᵖ⁻¹⁻ᵏ, todas a la vez (Aberth)
fn raices(a: &[f64]) -> Vec<C> {
    let p = a.len(); let mut z: Vec<C> = (0..p).map(|i| C::from_polar(0.97, 2.0 * PI * (i as f64 + 0.37) / p as f64)).collect();
    for _ in 0..80 { let mut e = 0f64; for j in 0..p { let q = z[j]; let (mut v, mut d) = (C::new(1.0, 0.0), C::default()); for h in a { d = d * q + v; v = v * q - h } let s: C = z.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, y)| (q - y).inv()).sum(); let u = v / (d - v * s); if u.is_finite() { z[j] -= u; e = e.max(u.norm_sqr()) } } if e < 1e-26 { break } } z
}
#[derive(Clone, Debug, Default)] pub struct Formantes { pub t0: f64, pub dt: f64, pub f: Vec<Vec<[f64; 2]>> }
/// Formantes [Hz, ancho] por predicción lineal: remuestreo al doble del techo, realce de agudos, ventana gaussiana y raíces
pub fn formantes(x: &[f64], fs: f64, techo: f64, cuantos: f64, ventana: f64, realce: f64, dt: f64) -> Formantes {
    let sr = (2.0 * techo).min(fs); let mut y = remuestrea(x, fs, sr); let dt = if dt > 0.0 { dt } else { ventana / 4.0 }; let (n, t0) = reparte(y.len() as f64 / sr, 2.0 * ventana, dt); let p = (2.0 * cuantos).round() as usize; realza(&mut y, sr, realce);
    let mitad = (2.0 * ventana * sr) as usize / 2; let nv = 2 * mitad; let c = (nv + 1) as f64 / 2.0; let bo = (-12f64).exp(); let w: Vec<f64> = (1..=nv).map(|i| ((-48.0 * (i as f64 - c).powi(2) / ((nv + 1) as f64).powi(2)).exp() - bo) / (1.0 - bo)).collect();
    let f = paralelo(n, |i| { let iz = ((t0 + i as f64 * dt) * sr - 0.5).floor() as i64; let v: Vec<f64> = (0..nv).map(|j| { let k = iz + 1 - mitad as i64 + j as i64; if k < 0 || k >= y.len() as i64 { 0.0 } else { y[k as usize] * w[j] } }).collect(); if v.len() <= p { return vec![] }
        let mut o: Vec<[f64; 2]> = raices(&burg(&v, p)).into_iter().filter(|z| z.im >= 0.0).map(|z| { let r = z.norm(); let r = if r > 1.0 { 1.0 / r } else { r }; [z.arg() * sr / (2.0 * PI), -r.ln() * sr / PI] }).filter(|q| q[0] >= 50.0 && q[0] <= sr / 2.0 - 50.0).collect(); o.sort_by(|a, b| a[0].total_cmp(&b[0])); o }); Formantes { t0, dt, f }
}

/* ---- pulsos, jitter y shimmer ---- */
/// Un pulso por ciclo: desde el centro de cada tramo sonoro, el siguiente es el lugar donde la onda más se parece a la del anterior
pub fn pulsos(x: &[f64], fs: f64, h: &Serie) -> Vec<f64> {
    let nx = x.len(); let mut o: Vec<f64> = vec![]; let pico = x.iter().map(|v| v.abs()).fold(0.0, f64::max); let ix = |t: f64| t * fs - 0.5;
    // parecido entre el ciclo centrado en t y los centrados en [a, b]; devuelve (lugar, parecido, pico de la onda allí)
    let busca = |t: f64, largo: f64, a: f64, b: f64| -> Option<(f64, f64, f64)> {
        let m = (largo / 2.0 * fs).round() as i64; let i0 = ix(t).round() as i64; let (ja, jb) = (ix(a).floor() as i64, ix(b).ceil() as i64); let g = |j: i64| if j < 0 || j >= nx as i64 { 0.0 } else { x[j as usize] };
        let r: Vec<(f64, f64)> = (ja - 1..=jb + 1).map(|j| { let (mut xy, mut xx, mut yy, mut p) = (0.0, 0.0, 0.0, 0f64); for k in -m..=m { let (u, v) = (g(i0 + k), g(j + k)); xy += u * v; xx += u * u; yy += v * v; p = p.max(v.abs()) } (if xx * yy > 0.0 { xy / (xx * yy).sqrt() } else { 0.0 }, p) }).collect();
        let (mut mejor, mut lugar, mut q) = (-1.0, NAN, 0.0); for k in 1..r.len() - 1 { let (l, c, d) = (r[k - 1].0, r[k].0, r[k + 1].0); if c > l && c >= d { let cu = 2.0 * c - l - d; let e = 0.5 * (d - l) / cu; let v = c + 0.5 * e * 0.5 * (d - l); if v > mejor { mejor = v; lugar = (ja - 1 + k as i64) as f64 + e; q = r[k].1 } } }
        if lugar.is_nan() { None } else { Some(((lugar + i0 as f64 * 0.0 + ix(t) - i0 as f64 + 0.5) / fs, mejor, q)) }
    };
    let mut i = 0; while i < h.v.len() { if h.v[i].is_nan() { i += 1; continue } let a = i; while i < h.v.len() && !h.v[i].is_nan() { i += 1 }
        let (ta, tb) = ((h.t0 + (a as f64 - 0.5) * h.dt).max(0.0), (h.t0 + (i as f64 - 0.5) * h.dt).min(nx as f64 / fs)); let tm = (ta + tb) / 2.0; let f = h.en(tm); if f.is_nan() { continue }
        let (u, v) = (ix(tm - 0.5 / f).ceil().max(1.0) as usize, (ix(tm + 0.5 / f).floor() as usize).min(nx.saturating_sub(2))); if u >= v { continue }
        // extremo absoluto, afinado con una parábola
        let k = (u..=v).max_by(|&p, &q| x[p].abs().total_cmp(&x[q].abs())).unwrap(); let (l, c, d) = (x[k - 1], x[k], x[k + 1]); let cu = 2.0 * c - l - d; let e = if cu != 0.0 { (0.5 * (d - l) / cu).clamp(-0.5, 0.5) } else { 0.0 }; let cen = (k as f64 + e + 0.5) / fs;
        let mut iz = vec![]; let mut t = cen; loop { let f = h.en(t); if f.is_nan() { break } let Some((q, r, p)) = busca(t, 1.0 / f, t - 1.25 / f, t - 0.8 / f) else { break }; t = q; if t < ta { if r > 0.7 && p > 0.023333 * pico { iz.push(t) } break } if r > 0.3 && p > 0.01 * pico { iz.push(t) } }
        let previo = o.last().copied(); iz.retain(|t| previo.is_none_or(|p| t - p > 0.8 / f)); iz.reverse(); o.extend(iz); o.push(cen);
        let mut t = cen; loop { let f = h.en(t); if f.is_nan() { break } let Some((q, r, p)) = busca(t, 1.0 / f, t + 0.8 / f, t + 1.25 / f) else { break }; t = q; if t > tb { if r > 0.7 && p > 0.023333 * pico { o.push(t) } break } if r > 0.3 && p > 0.01 * pico { o.push(t) } } } o
}
#[derive(Clone, Copy, Debug, Default)] pub struct Jitter { pub local: f64, pub absoluto: f64, pub rap: f64, pub ppq5: f64, pub ddp: f64 }
#[derive(Clone, Copy, Debug, Default)] pub struct Shimmer { pub local: f64, pub db: f64, pub apq3: f64, pub apq5: f64, pub apq11: f64, pub dda: f64 }
const TMIN: f64 = 0.0001; const TMAX: f64 = 0.02; const FT: f64 = 1.3; const FA: f64 = 1.6;
fn media(s: f64, n: usize) -> f64 { if n == 0 { NAN } else { s / n as f64 } }
/// ¿Los `k` intervalos desde i son ciclos seguidos, ni muy cortos ni muy largos ni muy distintos entre sí?
fn seguidos(p: &[f64], i: usize, k: usize) -> bool { i + k < p.len() && (i..i + k).all(|j| (TMIN..=TMAX).contains(&(p[j + 1] - p[j]))) && (i + 1..i + k).all(|j| { let r = (p[j + 1] - p[j]) / (p[j] - p[j - 1]); r <= FT && 1.0 / r <= FT }) }
pub fn jitter(p: &[f64]) -> Jitter {
    let d = |i: usize| p[i + 1] - p[i]; let (mut s, mut n) = (0.0, 0); for i in 0..p.len().saturating_sub(1) { let solo = seguidos(p, i, 1); let vec = (i > 0 && seguidos(p, i - 1, 2)) || seguidos(p, i, 2); if solo && vec { s += d(i); n += 1 } } let t = media(s, n);
    let des = |k: usize| { let (mut s, mut n) = (0.0, 0); for i in 0..p.len() { if seguidos(p, i, k) { s += if k == 2 { (d(i) - d(i + 1)).abs() } else { (d(i + k / 2) - (i..i + k).map(d).sum::<f64>() / k as f64).abs() }; n += 1 } } media(s, n) };
    let (l, r) = (des(2), des(3) / t); Jitter { local: l / t, absoluto: l, rap: r, ppq5: des(5) / t, ddp: 3.0 * r }
}
/// Tamaño de la onda en cada pulso: valor eficaz con ventana de Hann alrededor
fn tallas(x: &[f64], fs: f64, p: &[f64]) -> Vec<(f64, f64)> {
    (1..p.len().saturating_sub(1)).filter_map(|i| { let (a, b) = (p[i] - p[i - 1], p[i + 1] - p[i]); if !((TMIN..=TMAX).contains(&a) && (TMIN..=TMAX).contains(&b)) || (a / b).max(b / a) > FT { return None } let (iz, de) = (0.2 * a, 0.2 * b);
        let (u, v) = (((p[i] - iz) * fs - 0.5).ceil().max(0.0) as usize, (((p[i] + de) * fs - 0.5).floor() as usize).min(x.len() - 1)); if v < u + 2 { return None } let (mut s, mut z) = (0.0, 0.0);
        for (j, y) in x[u..=v].iter().enumerate() { let t = ((u + j) as f64 + 0.5) / fs - p[i]; let w = 0.5 + 0.5 * (PI * t / if t < 0.0 { iz } else { de }).cos(); s += (y * w).powi(2); z += w * w } Some((p[i], (s / z).sqrt())) }).collect()
}
pub fn shimmer(x: &[f64], fs: f64, p: &[f64]) -> Shimmer {
    let a = tallas(x, fs, p); let t: Vec<f64> = a.iter().map(|q| q.0).collect(); let v = |i: usize| a[i].1; let m = media(a.iter().map(|q| q.1).sum(), a.len());
    let ok = |i: usize, k: usize| i + k <= a.len() && (i + 1..i + k).all(|j| { let q = v(j) / v(j - 1); (TMIN..=TMAX).contains(&(t[j] - t[j - 1])) && q <= FA && 1.0 / q <= FA });
    let des = |k: usize| { let (mut s, mut n) = (0.0, 0); for i in 0..a.len() { if ok(i, k) { s += if k == 2 { (v(i) - v(i + 1)).abs() } else { (v(i + k / 2) - (i..i + k).map(v).sum::<f64>() / k as f64).abs() }; n += 1 } } media(s, n) / m };
    let (mut s, mut n) = (0.0, 0); for i in 0..a.len() { if ok(i, 2) { s += (20.0 * (v(i + 1) / v(i)).log10()).abs(); n += 1 } } let q = des(3); Shimmer { local: des(2), db: media(s, n), apq3: q, apq5: des(5), apq11: des(11), dda: 3.0 * q }
}

/* ---- espectro del trozo entero ---- */
/// Centro de gravedad, desviación, asimetría y curtosis del espectro de energía
pub fn momentos(x: &[f64], fs: f64) -> [f64; 4] {
    let n = x.len().next_power_of_two(); let mut b: Vec<C> = x.iter().map(|v| C::new(*v, 0.0)).collect(); b.resize(n, C::default()); FftPlanner::new().plan_fft_forward(n).process(&mut b); let e: Vec<(f64, f64)> = b[..=n / 2].iter().enumerate().map(|(k, z)| (k as f64 * fs / n as f64, z.norm_sqr())).collect();
    let s: f64 = e.iter().map(|q| q.1).sum(); let g = e.iter().map(|q| q.0 * q.1).sum::<f64>() / s; let m = |k: i32| e.iter().map(|q| (q.0 - g).powi(k) * q.1).sum::<f64>() / s; let v = m(2); [g, v.sqrt(), m(3) / v.powf(1.5), m(4) / (v * v) - 3.0]
}

/// Todo de una vez, para comparar: nada.exe --analiza audio.wav salida.json
pub fn todo(x: &[f64], fs: f64) -> serde_json::Value {
    use serde_json::json; let q = |v: f64| if v.is_finite() { json!(v) } else { serde_json::Value::Null }; let s = |s: &Serie| json!({"t0":s.t0,"dt":s.dt,"v":s.v.iter().map(|v| q(*v)).collect::<Vec<_>>()});
    let cc = altura(x, fs, &Altura::cruzada(75.0, 600.0)); let f = formantes(x, fs, 5000.0, 5.0, 0.025, 50.0, 0.0); let p = pulsos(x, fs, &cc); let j = jitter(&p); let h = shimmer(x, fs, &p); let m = momentos(x, fs);
    json!({"pitch_ac":s(&altura(x, fs, &Altura::auto(75.0, 600.0))),"pitch_cc":s(&cc),"pitch_acf":s(&altura(x, fs, &Altura::auto(50.0, 800.0).filtrada())),"pitch_ccf":s(&altura(x, fs, &Altura::cruzada(50.0, 800.0).filtrada())),"intensidad":s(&intensidad(x, fs, 75.0, 0.0)),
        "formantes":{"t0":f.t0,"dt":f.dt,"f":f.f},"hnr_cc":s(&armonicidad(x, fs, Metodo::Cruzada, 75.0, 0.01, 0.1, 1.0)),"hnr_ac":s(&armonicidad(x, fs, Metodo::Auto, 75.0, 0.01, 0.1, 4.5)),"pulsos":p,
        "jitter":{"local":q(j.local),"local_abs":q(j.absoluto),"rap":q(j.rap),"ppq5":q(j.ppq5),"ddp":q(j.ddp)},"shimmer":{"local":q(h.local),"local_db":q(h.db),"apq3":q(h.apq3),"apq5":q(h.apq5),"apq11":q(h.apq11),"dda":q(h.dda)},"espectro":{"cog":q(m[0]),"sd":q(m[1]),"skew":q(m[2]),"kurt":q(m[3])}})
}
