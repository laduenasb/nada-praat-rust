//! Medidas acústicas mono. Tiempo en segundos, frecuencia en Hz.
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::PI;
const NAN: f64 = f64::NAN;

#[derive(Debug, Clone, Copy)]
pub struct Ajustes {
    pub f0_min: f64,
    pub f0_max: f64,
    pub formante_max: f64,
    pub formantes: usize,
    pub ventana_ms: f64
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            f0_min: 75.,
            f0_max: 600.,
            formante_max: 5000.,
            formantes: 5,
            ventana_ms: 5.
        }
    }
}

#[derive(Debug, Default)]
#[allow(dead_code)] // la ventana conoce ya sus ejes
pub struct Espectrograma {
    pub t0: f64,
    pub dt: f64,
    pub f_max: f64,
    pub columnas: usize,
    pub filas: usize,
    pub db: Vec<u8>
}

#[derive(Debug, Default, Clone)]
pub struct Curva {
    pub t0: f64,
    pub dt: f64,
    pub v: Vec<f32>
}

#[derive(Debug)]
pub struct Informe {
    pub duracion: f64,
    pub sonoro: f64,
    pub f0_mediana: f64,
    pub f0_min: f64,
    pub f0_max: f64,
    pub f0_desv_semitonos: f64,
    pub intensidad_media: f64,
    pub jitter_local: f64,
    pub jitter_rap: f64,
    pub shimmer_local: f64,
    pub shimmer_apq3: f64,
    pub hnr: f64,
    pub f: [f64; 4],
    pub pulsos: usize,
    pub cortes: f64,
    pub avisos: Vec<String>
}

fn valid(fs: f64) -> bool {
    (1000.0..=384000.).contains(&fs)
}

fn s(x: f32) -> f64 {
    if x.is_finite() {
        x as f64
    } else {
        0.
    }
}

fn segmento(x: &[f32], fs: f64, a: f64, b: f64) -> &[f32] {
    if !valid(fs) {
        return &[]
    }
    x.get((a * fs).round() as usize..((b * fs).round() as usize).min(x.len())).unwrap_or_default()
}

fn db(p: f64) -> f64 {
    if p > 0. {
        10. * p.log10()
    } else {
        NAN
    }
}

fn media(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn med(mut v: Vec<f64>) -> f64 {
    v.retain(|a|a.is_finite());
    if v.is_empty() {
        return NAN
    }
    v.sort_unstable_by(f64::total_cmp);
    (v[v.len() / 2] + v[(v.len() - 1) / 2]) / 2.
}

fn cuadros(n: usize, fs: f64) -> usize {
    if n == 0 || !valid(fs) {
        0
    } else {
        (100. * n as f64 / fs).ceil() as usize
    }
}

fn centro(i: usize, fs: f64) -> usize {
    (i as f64 * fs / 100.).round() as usize
}

fn limite(x: f64, a: f64, b: f64, d: f64) -> f64 {
    if x.is_finite() {
        x.clamp(a, b)
    } else {
        d
    }
}

fn piso(f: f64) -> f64 {
    limite(f, 30., 1500., 75.)
}

pub(crate) fn paralelo<T: Send, F: Fn(usize) -> T + Sync>(n: usize, f: F) -> Vec<T> {
    let h = std::thread::available_parallelism().map_or(1, |x|x.get()).min(12).min(1 + n / 100);
    if h == 1 {
        return (0..n).map(f).collect()
    }
    std::thread::scope(|scope| {
        let f = &f;
        let jobs: Vec<_> = (0..h).map(|k|scope.spawn(move || (k * n / h..(k + 1) * n / h).map(f).collect::<Vec<_>>())).collect();
        jobs.into_iter().flat_map(|j|j.join().unwrap()).collect()
    })
}

fn bessel(x: f64) -> f64 {
    let (mut v, mut t) = (1., 1.);
    for k in 1..24 {
        t *= x * x / (4. * (k * k) as f64);
        v += t
    }
    v
}

/// RMS ponderado con Kaiser de beta 20, en dBFS. El silencio da NaN.
pub fn intensidad(x: &[f32], fs: f64, f0_min: f64) -> Curva {
    let n = cuadros(x.len(), fs);
    if n == 0 {
        return Curva::default()
    }
    let m = (3.2 * fs / piso(f0_min)).ceil() as usize;
    let w: Vec<_> = (0..=2 * m).map(|i|bessel(20. * (1. - (i as f64 / m as f64 - 1.).powi(2)).max(0.).sqrt())).collect();
    Curva {
        t0: 0.,
        dt: 0.01,
        v: paralelo(n,
        |i| {
            let c = centro(i, fs).min(x.len() - 1);
            let a = c.saturating_sub(m);
            let b = (c + m + 1).min(x.len());
            let (mut p, mut z) = (0., 0.);
            for (&y, &v) in x[a..b].iter().zip(&w[m + a - c..]) {
                p += s(y).powi(2) * v;
                z += v
            }
            db(p / z) as f32
        })
    }
}
#[allow(clippy::too_many_arguments)]
pub fn espectrograma(x: &[f32], fs: f64, desde: f64, hasta: f64, columnas: usize, filas: usize, f_max: f64, ventana_ms: f64) -> Espectrograma {
    if x.is_empty() || !valid(fs) || !desde.is_finite() || !hasta.is_finite() || hasta <= desde || columnas == 0 || filas == 0 || columnas.saturating_mul(filas) > 32_000_000 {
        return Espectrograma::default()
    }
    let f_max = limite(f_max, 1., fs / 2., fs / 2.);
    let dt = (hasta - desde) / columnas as f64;
    let t0 = desde + dt / 2.;
    let m = (fs * limite(ventana_ms, 0.2, 200., 5.) / 1000.).ceil() as usize;
    let n = (4 * m + 2).next_power_of_two();
    let fft = FftPlanner::<f32>::new().plan_fft_forward(n);
    let mut buf = vec![Complex::default(); n];
    let w: Vec<_> = (0..=2 * m).map(|i|(-12. * (i as f64 / m as f64 - 1.).powi(2)).exp() as f32).collect();
    let mut power = Vec::with_capacity(columnas * filas);
    let mut peak = 0f32;
    for i in 0..columnas {
        let c = ((t0 + i as f64 * dt) * fs).round();
        buf.fill(Complex::default());
        for (k, &v) in w.iter().enumerate() {
            let j = c + k as f64 - m as f64;
            if j >= 0. && j<x.len() as f64 {
                buf[k].re = (s(x[j as usize]) as f32) * v
            }
        }
        fft.process(&mut buf);
        for j in 0..filas {
            let f = f_max * j as f64 / (filas - 1).max(1) as f64;
            let k = f * n as f64 / fs;
            let q = k as usize;
            let a = buf[q].norm_sqr();
            let b = buf[q + 1].norm_sqr();
            let p = (a + (b - a) * k.fract() as f32) * (f.max(50.) as f32).powi(2);
            peak = peak.max(p);
            power.push(p)
        }
    }
    let db = power.into_iter().map(|p|(255. + (p / peak).log10() * (255. / 7.)).round() as u8).collect();
    Espectrograma {
        t0,
        dt,
        f_max,
        columnas,
        filas,
        db
    }
}

/// Potencia integrada por banda, en dBFS.
pub fn espectro_medio(x: &[f32], fs: f64, desde: f64, hasta: f64, ancho_hz: f64) -> Vec<(f32, f32)> {
    let x = segmento(x, fs, desde, hasta);
    if x.is_empty() {
        return vec![]
    }
    let bw = limite(ancho_hz, 1., fs / 2., 100.);
    let n = ((4. * fs / bw).ceil() as usize).clamp(256, 65536).next_power_of_two();
    let fft = FftPlanner::<f32>::new().plan_fft_forward(n);
    let mut buf = vec![Complex::default(); n];
    let mut bins = vec![0.; (fs / 2. / bw).ceil() as usize];
    let w: Vec<_> = (0..n).map(|i|(PI * i as f64 / n as f64).sin().powi(2)).collect();
    let mut z = 0.;
    for c in (0..x.len() + n / 2).step_by(n / 2) {
        buf.fill(Complex::default());
        let a = c.saturating_sub(n / 2);
        for (j, &y) in x[a..(c + n / 2).min(x.len())].iter().enumerate() {
            let k = n / 2 + a + j - c;
            buf[k].re = (s(y) * w[k]) as f32;
            z += w[k] * w[k]
        }
        fft.process(&mut buf);
        for (k, v) in buf[..=n / 2].iter().enumerate() {
            let i = ((k as f64 * fs / n as f64 / bw) as usize).min(bins.len() - 1);
            bins[i] += v.norm_sqr() as f64 * if k == 0 || k == n / 2 {
                1.
            } else {
                2.
            }
        }
    }
    bins.iter().enumerate().map(|(i, p)|(((i as f64 * bw + ((i + 1) as f64 * bw).min(fs / 2.)) / 2.) as f32, db(p / (z * n as f64)) as f32)).collect()
}

fn parabola(a: f64, b: f64, c: f64) -> f64 {
    let d = 2. * b - a - c;
    if d > 0. {
        ((c - a) / (2. * d)).clamp(-0.5, 0.5)
    } else {
        0.
    }
}

#[derive(Clone, Copy, Default)]
struct Pico {
    hz: f64,
    r: f64,
    valor: f64,
    prev: usize
}

fn rastrear(x: &[f32], fs: f64, a: &Ajustes) -> (Curva, Vec<f64>) {
    let count = cuadros(x.len(), fs);
    if count == 0 {
        return (Curva::default(), vec![])
    }
    let lo = piso(a.f0_min);
    let hi = limite(a.f0_max, lo + 1., 4000., 600.).max(lo + 1.).min(fs * 0.45);
    let lag = (fs / lo).ceil() as usize;
    let m = 2 * lag;
    let n = (2 * m + lag + 3).next_power_of_two();
    let mut plan = FftPlanner::<f64>::new();
    let fft = plan.plan_fft_forward(n);
    let inv = plan.plan_fft_inverse(n);
    let ac = |v: &mut [Complex<f64>]| {
        fft.process(v);
        for b in v.iter_mut() {
            *b = Complex::new(b.norm_sqr(), 0.)
        }
        inv.process(v)
    };
    let w: Vec<_> = (0..2 * m).map(|i|(PI * i as f64 / (2 * m) as f64).sin().powi(2)).collect();
    // Dividir por la autocorrelación de la ventana corrige el sesgo con el retardo.
    let mut ww = vec![Complex::default(); n];
    for (z, &v) in ww.iter_mut().zip(&w) {
        z.re = v
    }
    ac(&mut ww);
    let peak = x.iter().fold(0f64, |p, &y|p.max(s(y).abs()));
    let mut tracks = paralelo(count, |i| {
        let mut list = vec![Pico {
            valor: 0.43, ..Pico::default()
        }
        ];
        let c = centro(i, fs).min(x.len() - 1);
        let start = c.saturating_sub(m);
        let frame = &x[start..(c + m).min(x.len())];
        if frame.len()<lag || peak == 0. {
            return list.into_boxed_slice()
        }
        let mean = frame.iter().map(|&v|s(v)).sum::<f64>() / frame.len() as f64;
        let mut b = vec![Complex::default(); n];
        let mut amp = 0f64;
        for (j, &y) in frame.iter().enumerate() {
            let k = m + start + j - c;
            let v = s(y) - mean;
            b[k].re = w[k] * v;
            amp = amp.max(v.abs() * w[k])
        }
        if amp<peak * 0.003 {
            return list.into_boxed_slice()
        }
        list[0].valor += (0.5 - amp / peak * 20.).max(0.);
        ac(&mut b);
        let e = b[0].re / ww[0].re;
        if e <= 0. {
            return list.into_boxed_slice()
        }
        for k in 0..=lag + 1 {
            b[k].re /= e * ww[k].re
        }
        for k in ((fs / hi).floor() as usize).max(1)..=lag {
            let (l, r, h) = (b[k - 1].re, b[k].re, b[k + 1].re);
            if r > 0.27 && r>l && r >= h {
                let t = parabola(l, r, h);
                let hz = fs / (k as f64 + t);
                if hz<lo * 0.999 || hz>hi * 1.001 {
                    continue
                }
                let r = (r + (h - l) * t / 4.).min(1.);
                list.push(Pico {
                    hz: hz.clamp(lo,
                    hi),
                    r,
                    valor: r - 0.025 * (hi / hz).log2(),
                    prev: 0
                })
            }
        }
        if list.len() > 10 {
            list[1..].sort_unstable_by(|u, v|v.valor.total_cmp(&u.valor));
            list.truncate(10)
        }
        list.into_boxed_slice()
    });
    // Programación dinámica con estado sordo y coste en octavas.
    for i in 1..count {
        let (left, right) = tracks.split_at_mut(i);
        for p in &mut right[0] {
            let mut best = f64::NEG_INFINITY;
            for (j, q) in left[i - 1].iter().enumerate() {
                let cost = if p.hz * q.hz > 0. {
                    0.36 * (p.hz / q.hz).log2().abs()
                } else if p.hz == q.hz {
                    0.
                } else {
                    0.14
                };
                if q.valor - cost>best {
                    best = q.valor - cost;
                    p.prev = j
                }
            }
            p.valor += best
        }
    }
    let mut j = tracks[count - 1].iter().enumerate().max_by(|a, b|a.1.valor.total_cmp(&b.1.valor)).unwrap().0;
    let mut v = vec![f32::NAN; count];
    let mut r = vec![NAN; count];
    for i in (0..count).rev() {
        let p = tracks[i][j];
        if p.hz > 0. {
            v[i] = p.hz as f32;
            r[i] = p.r
        }
        j = p.prev
    }
    (Curva {
        t0: 0.,
        dt: 0.01,
        v
    }, r)
}

pub fn altura(x: &[f32], fs: f64, a: &Ajustes) -> Curva {
    rastrear(x, fs, a).0
}

// Sinc con ventana de Blackman, 256 fases. Se comparte el remuestreo entre cuadros.

fn remuestrea(x: &[f32], fs: f64, sr: f64) -> Vec<f64> {
    if fs == sr {
        return x.iter().map(|&v|s(v)).collect()
    }
    let q = sr / fs;
    let m = (12. / q).ceil() as usize;
    let table: Vec<Vec<_>> = (0..=256).map(|h| {
        let mut v: Vec<_> = (0..=2 * m).map(|k| {
            let d = k as f64 - m as f64 - h as f64 / 256.;
            let u = PI * d / m as f64;
            let t = PI * q * d;
            (0.42 + 0.5 * u.cos() + 0.08 * (2. * u).cos()) * if t.abs() < 1e-12 {
                1.
            } else {
                t.sin() / t
            }
        }).collect();
        let z = v.iter().sum::<f64>();
        for y in &mut v {
            *y /= z
        }
        v
    }).collect();
    paralelo((x.len() as f64 * q).ceil() as usize, |i| {
        let t = i as f64 / q;
        let k = t as usize;
        let a = k.saturating_sub(m);
        let b = (k + m + 1).min(x.len());
        x[a..b].iter().zip(&table[(t.fract() * 256.).round() as usize][a + m - k..]).map(|(&v, w)|s(v) * w).sum()
    })
}

fn burg(mut f: Vec<f64>, p: usize, sr: f64) -> Vec<[f32; 2]> {
    let mut b = f.clone();
    let mut a = vec![0.; p + 1];
    a[0] = 1.;
    for k in 1..=p {
        let (mut xy, mut en) = (0., 0.);
        for (&u, &v) in f[k..].iter().zip(&b[k - 1..]) {
            xy += u * v;
            en += u * u + v * v
        }
        if en <= 1e-35 {
            return vec![]
        }
        let r = (-2. * xy / en).clamp(-0.99999999, 0.99999999);
        for j in (k..f.len()).rev() {
            let u = f[j];
            let v = b[j - 1];
            f[j] = u + r * v;
            b[j] = v + r * u
        }
        for j in 1..=k / 2 {
            let old = a[j];
            a[j] += r * a[k - j];
            if j != k - j {
                a[k - j] += r * old
            }
        }
        a[k] = r
    }
    // Raíces simultáneas por Aberth con evaluación de Horner.
    let mut roots: Vec<_> = (0..p).map(|i|Complex::from_polar(1.01, 2. * PI * (i as f64 + 0.37) / p as f64)).collect();
    for _ in 0..50 {
        let mut err = 0f64;
        for j in 0..p {
            let z = roots[j];
            let mut v = Complex::new(1., 0.);
            let mut d = Complex::<f64>::default();
            for &h in &a[1..] {
                d = d * z + v;
                v = v * z + h
            }
            let mut sum = Complex::<f64>::default();
            for (k, &y) in roots.iter().enumerate() {
                if k != j {
                    sum += (z - y).inv()
                }
            }
            let step = v / (d - v * sum);
            roots[j] -= step;
            err = err.max(step.norm_sqr())
        }
        if err < 1e-20 {
            break
        }
    }
    let mut out = vec![];
    for z in roots {
        let hz = z.arg() * sr / (2. * PI);
        let bw = -z.norm().ln() * sr / PI;
        if hz > 50. && hz<sr / 2. - 50. && bw > 0. && out.len()<p / 2 {
            out.push([hz as f32, bw as f32])
        }
    }
    out.sort_unstable_by(|u, v|u[0].total_cmp(&v[0]));
    out
}

pub fn formantes(x: &[f32], fs: f64, a: &Ajustes) -> Vec<Vec<[f32; 2]>> {
    let n = cuadros(x.len(), fs);
    if n == 0 || a.formantes == 0 {
        return vec![vec![]; n]
    }
    let sr = (2. * limite(a.formante_max, 500., 48000., 5000.)).min(fs);
    let m = (sr * 0.025).round() as usize;
    let w: Vec<_> = (0..=2 * m).map(|j|(-12. * (j as f64 / m as f64 - 1.).powi(2)).exp()).collect();
    let alpha = (-100. * PI / sr).exp();
    let mut out = Vec::with_capacity(n);
    for first in (0..n).step_by(3000) {
        let offset = first.saturating_sub(10);
        let end = (first + 3000).min(n);
        let y = remuestrea(&x[centro(offset, fs)..centro(end + 10, fs).min(x.len())], fs, sr);
        out.extend(paralelo(end - first, |i| {
            let c = centro(first + i - offset, sr);
            let mut f = vec![0.; w.len()];
            for j in c.saturating_sub(m).max(1)..(c + m + 1).min(y.len()) {
                let k = m + j - c;
                f[k] = (y[j] - alpha * y[j - 1]) * w[k]
            }
            burg(f, 2 * a.formantes.min(12), sr)
        }))
    }
    out
}

fn frecuencia(c: &Curva, t: f64) -> f64 {
    let k = ((t - c.t0) / c.dt).round();
    if k < -0.5 {
        return NAN
    }
    c.v.get(k as usize).map_or(NAN, |&v|v as f64)
}

/// Extremos de igual polaridad en vecindades del siguiente período predicho.
pub fn pulsos(x: &[f32], fs: f64, c: &Curva) -> Vec<f64> {
    let mut out = vec![];
    if !valid(fs) || x.len() < 3 || !c.dt.is_finite() || c.dt <= 0. {
        return out
    }
    let mut i = 0;
    while i<c.v.len() {
        let ok = |v: f32| (20.0..=fs / 3.).contains(&(v as f64));
        if !ok(c.v[i]) {
            i += 1;
            continue
        }
        let start = i;
        while i<c.v.len() && ok(c.v[i]) {
            i += 1
        }
        let bound = |j: usize|(((c.t0 + (j as f64 - 0.5) * c.dt) * fs).ceil() as usize).clamp(1, x.len() - 1);
        let mut l = bound(start);
        let end = bound(i);
        let mut h = (l + (fs / c.v[start] as f64).ceil() as usize).min(end);
        let mut sign = 0.;
        while l<h {
            let val = |j: usize|if sign == 0. {
                s(x[j]).abs()
            } else {
                sign * s(x[j])
            };
            let mut j = l;
            for k in l + 1..h {
                if val(k)>val(j) {
                    j = k
                }
            }
            if sign == 0. && s(x[j]) != 0. {
                sign = s(x[j]).signum()
            }
            let (a, b, d) = (s(x[j - 1]) * sign, s(x[j]) * sign, s(x[j + 1]) * sign);
            let pos = j as f64 + parabola(a, b, d);
            let hz = frecuencia(c, pos / fs);
            if !ok(hz as f32) {
                break
            }
            if b > 0. && b >= a && b >= d {
                out.push(pos / fs)
            }
            let p = fs / hz;
            l = ((pos + 0.62 * p).round() as usize).max(j + 1);
            h = ((pos + 1.38 * p).round() as usize).min(end)
        }
    }
    out
}

fn variacion(v: &[f64], factor: f64) -> (f64, f64) {
    let mut local = vec![];
    let mut triple = vec![];
    let mut base = vec![];
    let ok = |a: f64, b: f64|a > 0. && b > 0. && a <= factor * b && b <= factor * a;
    for (i, &y) in v.iter().enumerate() {
        let prev = i > 0 && ok(y, v[i - 1]);
        let next = i + 1<v.len() && ok(y, v[i + 1]);
        if prev || next {
            base.push(y)
        }
        if prev {
            local.push((y - v[i - 1]).abs())
        }
        if prev && next {
            triple.push((2. * y - v[i - 1] - v[i + 1]).abs() / 3.)
        }
    }
    (media(&local) / media(&base), media(&triple) / media(&base))
}

// Busca parciales intensos que no encajan en la serie de la F0 elegida.
// Se muestrean como máximo unos 80 cuadros para limitar el coste del informe.
fn inarmonica(x: &[f32], fs: f64, curva: &Curva) -> bool {
    let m = (fs * 0.04) as usize;
    let n = (4 * m).next_power_of_two();
    let fft = FftPlanner::<f32>::new().plan_fft_forward(n);
    let mut buf = vec![Complex::default(); n];
    let mut total = 0;
    let mut conflictos = 0;
    for i in (0..curva.v.len()).step_by(1 + curva.v.len() / 80) {
        let f0 = curva.v[i] as f64;
        let c = centro(i, fs);
        if !f0.is_finite() || c < m || c + m > x.len() { continue }
        total += 1;
        buf.fill(Complex::default());
        for (k, &v) in x[c-m..c+m].iter().enumerate() {
            let w = (PI * k as f64 / (2 * m) as f64).sin();
            buf[k].re = (s(v) * w * w) as f32;
        }
        fft.process(&mut buf);
        let band = &buf[..((2000. * n as f64 / fs) as usize).min(n / 2)];
        let ref_p = band.iter().map(|v| v.norm_sqr()).fold(0f32, f32::max);
        for k in 2..band.len()-1 {
            let p = band[k].norm_sqr();
            if p < 0.12 * ref_p || p <= band[k-1].norm_sqr() || p <= band[k+1].norm_sqr() {
                continue
            }
            let offset = parabola(
                (band[k-1].norm_sqr() as f64).ln(),
                (p as f64).ln(),
                (band[k+1].norm_sqr() as f64).ln(),
            );
            let f = (k as f64 + offset) * fs / n as f64;
            if f > 60. && (f - f0 * (f/f0).round()).abs() > (0.05*f0).max(0.015*f).max(3.) {
                conflictos += 1;
                break
            }
        }
    }
    total >= 3 && conflictos * 4 > total
}

/// Sonoro, cortes, jitter y shimmer son fracciones. F son medianas en cuadros sonoros.
pub fn informe(x: &[f32], fs: f64, desde: f64, hasta: f64, a: &Ajustes) -> Informe {
    let x = segmento(x, fs, desde, hasta);
    let duracion = if valid(fs) {
        x.len() as f64 / fs
    } else {
        0.
    };
    let (c, r) = rastrear(x, fs, a);
    let mut hz: Vec<_> = c.v.iter().filter(|v|v.is_finite()).map(|&v|v as f64).collect();
    let sonoro = hz.len() as f64 / c.v.len() as f64;
    let mut avisos = vec![];
    if duracion < 0.3 {
        avisos.push("Tramo corto para estimar perturbaciones.".into())
    }
    let mut en = 0.;
    let mut clip = 0;
    let mut bad = false;
    for &y in x {
        en += s(y).powi(2);
        clip += usize::from(y.abs() >= 0.999);
        bad |= !y.is_finite()
    }
    if bad {
        avisos.push("Muestras no finitas sustituidas por cero.".into())
    }
    if clip > 0 && clip * 1000 >= x.len() {
        avisos.push("Posible saturación.".into())
    }
    let intensidad_media = db(en / x.len() as f64);
    let mut cortes = 0.;
    let mut gap = 0;
    let mut seen = false;
    for y in &c.v {
        if y.is_finite() {
            if seen && gap as f64 * 0.01 > 1.25 / piso(a.f0_min) {
                cortes += gap as f64
            }
            seen = true;
            gap = 0
        } else {
            gap += 1
        }
    }
    cortes /= c.v.len() as f64;
    let f0_min = hz.iter().copied().reduce(f64::min).unwrap_or(NAN);
    let f0_max = hz.iter().copied().reduce(f64::max).unwrap_or(NAN);
    let f0_mediana = med(hz.clone());
    for y in &mut hz {
        *y = 12. * y.log2()
    }
    let avg = media(&hz);
    let f0_desv_semitonos = if hz.len() > 1 {
        (hz.iter().map(|y|(y - avg).powi(2)).sum::<f64>() / (hz.len() - 1) as f64).sqrt()
    } else {
        NAN
    };
    let hnr = med(r.iter().map(|&y|db(y / (1. - y).max(1e-10))).collect());
    if hz.is_empty() {
        avisos.push("Sin voz periódica detectable.".into())
    }
    if en > 0. && (sonoro < 0.25 || hnr < 5.) {
        avisos.push("Señal muy ruidosa o poco periódica.".into())
    }
    let jumps = c.v.windows(2).filter(|v|(v[0] / v[1]).log2().abs() > 0.25).count();
    if (sonoro < 0.1 && en > 0.) || hnr < 8. || jumps > 2 + hz.len() / 25 || inarmonica(x, fs, &c) {
        avisos.push("Posible mezcla o voz irregular. Se presupone una sola voz.".into())
    }
    let pp = pulsos(x, fs, &c);
    let mut periods = vec![];
    let mut amps = vec![];
    for pair in pp.windows(2) {
        let d = pair[1] - pair[0];
        let t = (pair[1] + pair[0]) / 2.;
        if !(0.6..=1.4).contains(&(d * frecuencia(&c, t))) {
            periods.push(NAN);
            amps.push(NAN);
            continue
        }
        periods.push(d);
        let j = (pair[0] * fs).round() as usize;
        let m = (d * fs / 2.).round() as usize;
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for &y in &x[j.saturating_sub(m)..(j + m + 1).min(x.len())] {
            low = low.min(s(y));
            high = high.max(s(y))
        }
        amps.push(high - low)
    }
    let (jitter_local, jitter_rap) = variacion(&periods, 1.3);
    let (shimmer_local, shimmer_apq3) = variacion(&amps, 1.6);
    let mut f = [NAN; 4];
    if !hz.is_empty() {
        let frames = formantes(x, fs, a);
        for (k, y) in f.iter_mut().enumerate() {
            *y = med(frames.iter().zip(&c.v).filter(|(_, v)|v.is_finite()).filter_map(|(v, _)|v.get(k).map(|p|p[0] as f64)).collect())
        }
    }
    Informe {
        duracion,
        sonoro,
        f0_mediana,
        f0_min,
        f0_max,
        f0_desv_semitonos,
        intensidad_media,
        jitter_local,
        jitter_rap,
        shimmer_local,
        shimmer_apq3,
        hnr,
        f,
        pulsos: pp.len(),
        cortes,
        avisos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn onda(fs:f64, f:f64, pendiente:f64)->Vec<f32>{
        (0..fs as usize).map(|i|{
            let t=i as f64/fs;
            (0.5*(2.*PI*t*(f+0.5*pendiente*t)).sin()) as f32
        }).collect()
    }

    #[test]
    fn tonos_y_barridos(){
        for fs in [8000.,44100.,96000.] {
            for (f,k) in [(83.2,0.),(445.7,0.),(110.,260.)] {
                let x=onda(fs,f,k);
                let c=altura(&x,fs,&Ajustes::default());
                for i in 5..95 {
                    let ideal=f+k*i as f64/100.;
                    assert!((c.v[i] as f64/ideal-1.).abs()<0.001,
                        "{fs} cuadro {i} esperado {ideal} medido {}",c.v[i]);
                }
            }
        }
    }

    #[test]
    fn niveles_y_espectros(){
        let x=onda(16000.,1000.,0.);
        for nivel in [1.,0.1,0.01] {
            let y:Vec<_>=x.iter().map(|v|v*nivel).collect();
            let target=db(0.125*(nivel as f64).powi(2));
            let c=intensidad(&y,16000.,75.);
            assert!((c.v[50] as f64-target).abs()<0.01);
            let l=espectro_medio(&y,16000.,0.,1.,100.);
            let p=l.iter().map(|v|10f64.powf(v.1 as f64/10.)).sum();
            assert!((db(p)-target).abs()<0.01);
        }
        let g=espectrograma(&x,16000.,0.2,0.8,60,201,4000.,20.);
        assert_eq!(g.db.len(),12060);
        assert!(g.db.chunks(201).all(|v|v[50]>=254&&v[10]<10));
    }

    #[test]
    fn vocal(){
        let fs=10000.;
        let mut y=vec![0.;10000];
        for i in (0..10000).step_by(100){y[i]=1.}
        let form=[500.,1500.,2500.,3500.,4500.];
        for (&f,bw) in form.iter().zip([65.,90.,120.,150.,200.]){
            let r=(-PI*bw/fs).exp();
            let mut u=0.;
            let mut v=0.;
            for w in &mut y {
                *w+=2.*r*(2.*PI*f/fs).cos()*u-r*r*v;
                v=u;
                u=*w;
            }
        }
        for i in 1..y.len(){y[i]+=(-100.*PI/fs).exp()*y[i-1]}
        let x:Vec<_>=y.iter().map(|v|*v as f32).collect();
        let f=formantes(&x,fs,&Ajustes::default());
        assert_eq!(f[50].len(),5);
        for (p,h) in f[50].iter().zip(form){
            let error=p[0] as f64-h;
            println!("F {h} Hz, error {error} Hz");
            assert!(error.abs()<2.&&p[1]>0.);
        }
    }

    #[test]
    fn perturbaciones(){
        let mut x=vec![0.;40000];
        for i in (0..40000).step_by(400){x[i]=0.735;x[i+204]=0.665}
        let r=informe(&x,20000.,0.,2.,&Ajustes::default());
        for (v,t) in [(r.jitter_local,0.04),(r.jitter_rap,0.08/3.),
            (r.shimmer_local,0.10),(r.shimmer_apq3,0.20/3.)]{
            assert!((v-t).abs()<0.001,"{r:?}")
        }
    }

    #[test]
    fn armonicidad(){
        let mut x=onda(48000.,220.3,0.);
        let mut seed=9u32;
        let ruido:Vec<_>=x.iter().map(|_|{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as i32 as f64
        }).collect();
        let g=(x.iter().map(|v|s(*v).powi(2)).sum::<f64>()
            /ruido.iter().map(|v|v*v).sum::<f64>()/100.).sqrt();
        for (v,z) in x.iter_mut().zip(ruido){*v+=(z*g) as f32}
        let r=informe(&x,48000.,0.,1.,&Ajustes::default());
        assert!((r.hnr-20.).abs()<1.,"{r:?}");
    }

    #[test]
    fn extremos(){
        for x in [vec![],vec![1.],vec![f32::NAN;500],vec![0.;8000]]{
            for fs in [8000.,96000.]{
                let a=Ajustes::default();
                let r=informe(&x,fs,0.,1.,&a);
                assert_eq!(r.pulsos,0);
                assert!(r.f0_mediana.is_nan());
                intensidad(&x,fs,75.);
                formantes(&x,fs,&a);
                espectrograma(&x,fs,0.,1.,12,8,5000.,5.);
                espectro_medio(&x,fs,0.,1.,100.);
            }
        }
    }

    #[test]
    fn pausas_y_mezcla() {
        let fs=16000.;
        let mut x=onda(fs,220.,0.);
        x[4800..9600].fill(0.);
        let c=altura(&x,fs,&Ajustes::default());
        assert!(pulsos(&x,fs,&c).iter().all(|&t| t<0.31 || t>0.59));
        let solo=informe(&x,fs,0.,1.,&Ajustes::default());
        assert!(!solo.avisos.iter().any(|v|v.contains("mezcla")));
        let mut y=onda(fs,220.,0.);
        for (a,b) in y.iter_mut().zip(onda(fs,307.,0.)){ *a+=b; }
        let r=informe(&y,fs,0.,1.,&Ajustes::default());
        assert!(r.avisos.iter().any(|v|v.contains("mezcla")),"{r:?}");
    }
}


