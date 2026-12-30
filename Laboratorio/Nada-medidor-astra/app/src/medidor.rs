// Medidor de la melodía. Es el mismo de «prueba ciega/extraer.py» (suma armónica y camino de Viterbi), contrastado con PRAAT.
// Estado de cada centésima: 0 nada · 1 los dos coinciden (35 cents) · 2 coinciden a medias o es una nota tenue · 3 discrepan.
use crate::audio::{hilos, wav16, SR};
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::{path::Path, process::Command, sync::{atomic::{AtomicU32, Ordering}, Arc}};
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

/// PRAAT, pasadas de subarmónicos con tres suelos; se queda con la mediana.
/// PRAAT centra sus ventanas según la duración exacta del archivo y remuestrea a 2500 Hz: si el centro cae justo entre dos muestras deja sin
/// valor cerca de la mitad de la melodía. Por eso cada suelo se mide con dos duraciones que difieren 0,4 ms y se usa la que da más valores.
/// Con Sa agudo el techo llega a 1250 Hz y PRAAT, que exige una frecuencia máxima estrictamente mayor que el techo, se niega a medir. Entonces la
/// máxima es el siguiente múltiplo de 50 Hz (los 10 ms del paso siguen siendo un número entero de muestras) y las dos duraciones se acortan en la
/// misma proporción para seguir separadas media muestra del audio remuestreado. Por debajo de 1250 Hz no cambia nada.
/// Devuelve (techo, frecuencia máxima, muestras que se añaden a cada copia).
fn ajuste_praat(sa: f64) -> (f64, f64, [usize; 2]) {
    let techo = (sa * 4.1).round(); let maxima = if techo < 1250.0 { 1250.0 } else { ((techo / 50.0).floor() + 1.0) * 50.0 };
    (techo, maxima, [0.4, 0.8].map(|ms| (ms * SR as f64 / 1000.0 * (1250.0 / maxima)).round() as usize))
}
/// Con el equipo muy cargado, PRAAT se quedó alguna vez parado al arrancar y la medida no acababa nunca. Pasado el límite se cierra y se devuelve un error.
fn con_limite(c: &mut Command, limite: std::time::Duration) -> std::io::Result<std::process::Output> {
    use std::io::Read; use std::process::Stdio;
    let mut h = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?; let (mut so, mut se) = (h.stdout.take().unwrap(), h.stderr.take().unwrap());
    let a = std::thread::spawn(move || { let mut v = vec![]; let _ = so.read_to_end(&mut v); v }); let b = std::thread::spawn(move || { let mut v = vec![]; let _ = se.read_to_end(&mut v); v });
    let t = std::time::Instant::now(); let status = loop { if let Some(s) = h.try_wait()? { break s } if t.elapsed() > limite { let _ = h.kill(); let _ = h.wait(); return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "PRAAT no respondió a tiempo")) } std::thread::sleep(std::time::Duration::from_millis(20)); };
    Ok(std::process::Output { status, stdout: a.join().unwrap_or_default(), stderr: b.join().unwrap_or_default() })
}
fn praat(exe: &Path, x: &[f32], sa: f64, n: usize) -> Result<Vec<f32>, String> {
    static NUM: AtomicU32 = AtomicU32::new(0); let (techo, maxima, extra) = ajuste_praat(sa);
    let d = std::env::temp_dir().join(format!("nada-praat-{}-{}", std::process::id(), NUM.fetch_add(1, Ordering::Relaxed))); std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let limite = std::time::Duration::from_secs(60 + (n / 100) as u64); // lo normal es mucho menos que la duración del audio
    let r = (|| { for (k, mas) in [("a0.wav", extra[0]), ("a1.wav", extra[1])] { let mut y = x[..n * H].to_vec(); y.resize(n * H + mas, 0.0); std::fs::write(d.join(k), wav16(&y)).map_err(|e| e.to_string())?; } std::fs::write(d.join("altura.praat"), include_str!("altura.praat")).map_err(|e| e.to_string())?;
        let su: Vec<f64> = match std::env::var("NADA_SUELOS") { Ok(t) => t.split(',').map(|q| if q == "s" { (sa * 0.7).round() } else { q.parse().unwrap() }).collect(), _ => vec![(sa * 0.7).round(), 60.0, 110.0] }; let hs: Vec<_> = su.iter().flat_map(|lo| [(*lo, "a0.wav"), (*lo, "a1.wav")]).map(|(lo, au)| { let mut c = Command::new(exe); c.current_dir(&d).args(["--run", "--utf8", "--no-pref-files", "altura.praat", au, &format!("{lo}"), &format!("{techo}"), &format!("{maxima}")]); #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } std::thread::spawn(move || con_limite(&mut c, limite).or_else(|_| con_limite(&mut c, limite))) }).collect();
        let mut ys = vec![]; for h in hs { let o = h.join().unwrap().map_err(|e| format!("PRAAT no arrancó: {e}"))?; let t = String::from_utf8_lossy(&o.stdout); let l: Vec<(f64, f32)> = t.lines().filter_map(|l| { let mut p = l.split_whitespace(); let a = p.next()?.parse().ok()?; let h = p.next()?; Some((a, h.parse::<f64>().map(|h| (1200.0 * (h / sa).log2()) as f32).unwrap_or(f32::NAN))) }).collect();
            if l.len() < n * 8 / 10 { return Err(format!("PRAAT no pudo medir este audio. {}", String::from_utf8_lossy(&o.stderr).chars().take(200).collect::<String>())) }
            ys.push((0..n).map(|i| { let g = i as f64 / 100.0; let k = l.partition_point(|q| q.0 < g - 0.005).min(l.len() - 1); if (l[k].0 - g).abs() > 0.012 || l[k].1 < -617.0 { f32::NAN } else { l[k].1 } }).collect::<Vec<f32>>()); }
        let va = |y: &Vec<f32>| y.iter().filter(|v| !v.is_nan()).count(); let ys: Vec<Vec<f32>> = ys.chunks(2).map(|p| if va(&p[0]) >= va(&p[1]) { p[0].clone() } else { p[1].clone() }).collect();
        Ok((0..n).map(|i| { let mut z: Vec<f32> = ys.iter().map(|y| y[i]).filter(|v| !v.is_nan()).collect(); z.sort_by(f32::total_cmp); match z.len() { 0 => f32::NAN, 1 => z[0], 2 => (z[0] + z[1]) / 2.0, n => if n % 2 == 1 { z[n / 2] } else { (z[n / 2 - 1] + z[n / 2]) / 2.0 } } }).collect()) })();
    let _ = std::fs::remove_dir_all(&d); r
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
    // notas que el filtro descarta y PRAAT también ve: punteadas, salvo que sean el bordón
    let z: Vec<bool> = (0..n).map(|i| !v[i] && (c[i] - p[i]).abs() <= 35.0 && fz[i] > 0.18 && !(fz[i] < 0.45 && q[i] && [0.0, 702.0, 498.0, 1088.0].iter().any(|b| pliega(c[i] - b).abs() < 15.0))).collect();
    for (a, b) in tramos(&z) { if b - a >= 8 { es[a..b].fill(2) } } (es, fz, ref_)
}

// En huecos más cortos que el rescate normal, exigir dos bordes firmes,
// movimiento y dos lecturas reales. No interpolar ni declarar firme.
fn huecos_breves(c: &[f32], p: &[f32], es: &mut [u8]) {
    let vacio: Vec<_> = es.iter().map(|&e| e == 0).collect();
    for (a, b) in tramos(&vacio) {
        if a < 3 || b + 3 > c.len() || b - a >= 8 { continue }
        let tramo = &c[a - 1..=b];
        if es[a-3..a] == [1; 3] && es[b..b+3] == [1; 3]
            && rango(tramo) >= 9.0
            && tramo.windows(2).all(|w| (w[1] - w[0]).abs() <= 65.0)
            && (a..b).all(|i| (c[i] - p[i]).abs() <= 35.0)
        {
            es[a..b].fill(2);
        }
    }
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

pub struct Medida { pub sa: f64, pub cand: Vec<Cand>, pub c: Vec<f32>, pub alt: Vec<f32>, pub contraste: Vec<f32>, pub rescatadas: usize, pub es: Vec<u8>, pub fz: Vec<f32>, pub deriva: Vec<(f64, f64)>, pub praat: Option<String> }
pub fn mide(x: &[f32], sa: Option<f64>, esc: &[i32], exe: Option<&Path>, av: &AtomicU32) -> Medida {
    av.store(3, Ordering::Relaxed); let solicitado = sa; let cand = match sa { Some(s) => vec![Cand { sa: s, p: 0.0 }], None => busca_sa(x, esc, av) }; let mut sa = cand[0].sa; let n = x.len() / H;
    let (mut c, mut v) = nuestro(x, sa, av);
    // si la melodía choca con el techo del rango, se mide una octava más arriba
    let son = v.iter().filter(|q| **q).count().max(1); if (0..n).filter(|&i| v[i] && c[i] > 2380.0).count() * 100 > son * 4 { sa *= 2.0; let r = nuestro(x, sa, av); c = r.0; v = r.1 }
    av.store(62, Ordering::Relaxed); let (mut p, pe) = if std::env::var_os("NADA_SEG").is_some() { (crate::segunda::mide(x, sa), None) } else { match exe { None => (vec![f32::NAN; n], Some("No encuentro PRAAT: toda la curva queda sin contrastar.".to_string())), Some(e) => match praat(e, x, sa, n) { Ok(p) => (p, None), Err(m) => (vec![f32::NAN; n], Some(m)) } } };
    av.store(90, Ordering::Relaxed); let f = fuerza(x, &c, sa); let (mut es, mut fz, referencia) = junta(&c, &v, &p, &f);
    huecos_breves(&c, &p, &mut es);
    let cambios = octavas_breves(&mut c, &p, &mut es);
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
    let alt = (0..n).map(|i| if es[i] == 3 { p[i] } else { f32::NAN }).collect(); av.store(100, Ordering::Relaxed); Medida { sa, cand, c, alt, contraste:p, rescatadas: es.iter().zip(&v).filter(|(e,voiced)| **e==2 && !**voiced).count(), es, fz, deriva, praat: pe }
}
#[cfg(test)]
mod tests_estudio {
    use super::*;
    #[test]
    fn hueco_con_movimiento_y_doble_apoyo() {
        let c = [0.,0.,0.,12.,24.,32.,32.,32.];
        let base = [1,1,1,0,0,1,1,1];
        let mut e = base;
        huecos_breves(&c, &c, &mut e);
        assert_eq!(e, [1,1,1,2,2,1,1,1]);
        let mut e = base;
        let mut p = c;
        p[4] = f32::NAN;
        huecos_breves(&c, &p, &mut e);
        assert_eq!(e, base);
        huecos_breves(&[0.;8], &[0.;8], &mut e);
        assert_eq!(e, base);
    }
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
        let m = mide(&x, Some(140.), &[], None, &AtomicU32::new(0));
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
        let m = mide(&x, Some(140.), &[], None, &AtomicU32::new(0));
        assert_eq!(m.sa, 140.);
        let hz = m.sa * 2f64.powf(mediana(&m.c[210..390]) as f64 / 1200.);
        assert!((hz - 620.).abs() < 2.);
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
            rescatadas:0,es:vec![0],fz:vec![0.],deriva:vec![],praat:None};
        let v=crate::doc::a_json(&m);
        assert_eq!(v["suena"].as_f64(),Some(0.0));
        assert_eq!(v["coinciden"].as_f64(),Some(0.0));
    }
}
#[cfg(test)]
mod tests_praat {
    #[cfg(windows)] #[test]
    fn un_programa_parado_no_cuelga_la_medida() {
        let t = std::time::Instant::now(); let mut c = Command::new("ping"); c.args(["-n", "30", "127.0.0.1"]);
        assert_eq!(con_limite(&mut c, std::time::Duration::from_millis(400)).unwrap_err().kind(), std::io::ErrorKind::TimedOut); assert!(t.elapsed().as_secs() < 5);
        let mut c = Command::new("cmd"); c.args(["/C", "echo hola"]); assert!(String::from_utf8_lossy(&con_limite(&mut c, std::time::Duration::from_secs(20)).unwrap().stdout).contains("hola"));
    }
    use super::*;
    #[test]
    fn ajuste_identico_por_debajo_de_1250() {
        for k in 4000..=100_000 { let sa = k as f64 / 100.0; let (t, m, e) = ajuste_praat(sa); assert_eq!(t, (sa * 4.1).round());
            if t < 1250.0 { assert_eq!((m, e), (1250.0, [6, 13]), "Sa {sa}"); assert_eq!(format!("{m}"), "1250") }
            else { assert!(m > t && m <= t + 50.0 && m % 50.0 == 0.0 && e[0] > 0 && e[1] > e[0], "Sa {sa}: techo {t}, máxima {m}, {e:?}") }
            for suelo in [(sa * 0.7).round(), 60.0, 110.0] { assert!(suelo < t, "Sa {sa}: suelo {suelo}, techo {t}") } }
        assert!(include_str!("altura.praat").contains("To Pitch (shs): 0.01, suelo, 15, maxima, 15, 0.84, techo, 48"));
    }
    /// Escalera de tonos con ocho armónicos; devuelve (acierto a menos de 20 cents, cuadros con valor) de cada escalón, sin sus bordes.
    fn escalera(exe: &Path, sa: f64, notas: &[f64]) -> Result<Vec<(f64, f64)>, String> {
        let l = SR * 6 / 10; let mut fase = 0.0; let x: Vec<f32> = (0..l * notas.len()).map(|i| { fase += sa * 2f64.powf(notas[i / l] / 1200.0) / SR as f64;
            (1..=8).map(|h| (2.0 * std::f64::consts::PI * fase * h as f64).sin() * 0.7f64.powi(h)).sum::<f64>() as f32 * 0.25 }).collect();
        let p = praat(exe, &x, sa, x.len() / H)?;
        Ok(notas.iter().enumerate().map(|(k, c)| { let q = &p[k * 60 + 10..k * 60 + 50]; let v = q.iter().filter(|y| !y.is_nan()).count() as f64; (q.iter().filter(|y| (**y as f64 - c).abs() < 20.0).count() as f64 / v.max(1.0), v / 40.0) }).collect())
    }
    /// Necesita PRAAT:  NADA_PRAAT=ruta/Praat.exe cargo test
    #[test]
    fn praat_mide_con_sa_agudo() {
        let Some(exe) = std::env::var_os("NADA_PRAAT") else { eprintln!("Sin NADA_PRAAT: no se ejecuta PRAAT."); return }; let exe = Path::new(&exe);
        // 304,9 y 305 Hz dejan el techo justo en 1250; con 350 Hz, 2350 cents son 1360 Hz, por encima del límite antiguo
        for sa in [120.0, 304.7, 304.9, 305.0, 350.0, 400.0, 500.0] { let r = escalera(exe, sa, &[0.0, 386.0, 702.0, 1200.0, 2000.0, 2350.0]).unwrap_or_else(|e| panic!("Sa {sa}: {e}"));
            eprintln!("Sa {sa}: {r:?}"); // los dos últimos escalones rozan el techo del rango, donde PRAAT ya fallaba algún cuadro suelto
            assert!(r.iter().enumerate().all(|(k, (a, v))| { let m = if k < 4 { 0.95 } else { 0.8 }; *a >= m && *v >= m }), "Sa {sa}: {r:?}") }
        // un ajuste imposible (suelo de 110 Hz con techo de 82) tiene que dar error, no una curva vacía
        assert!(escalera(exe, 20.0, &[1200.0]).is_err());
    }
}
