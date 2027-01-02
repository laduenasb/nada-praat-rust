// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/NUMrandom.cpp (Paul Boersma; Mersenne Twister de 64 bits de Takuji Nishimura y Makoto Matsumoto)
//! y las distribuciones de dwsys/NUM2.cpp (David Weenink; binomial de James Theiler y Brian Gough, GSL).
use crate::cmath::*;
use crate::largo::Largo;
use crate::numrandom_datos::CLAVES;
use crate::numspecfunc::NUMlnGamma;
use praat_melder::{throw, R};
use std::cell::Cell;
use std::sync::{Mutex, MutexGuard};

const NN: usize = 312;
const MM: usize = 156;
const MATRIX_A: u64 = 0xB5026F5AA96619E9;
const UM: u64 = 0xFFFFFFFF80000000;
const LM: u64 = 0x7FFFFFFF;
pub const NUMrandom_numberOfChannels: usize = 403;

#[derive(Clone)]
struct Estado { array: [u64; NN], index: usize, secondAvailable: bool, y: f64 }
impl Estado {
    fn init_genrand64(&mut self, seed: u64) -> u64 {
        self.array[0] = seed;
        for i in 1..NN {
            let a = self.array[i - 1];
            self.array[i] = 6364136223846793005u64.wrapping_mul(a ^ a >> 62).wrapping_add(i as u64);
        }
        self.index = NN;
        self.secondAvailable = false;
        self.array[NN - 1]
    }
    fn init_by_array64(&mut self, init_key: &[u64]) {
        self.init_genrand64(19650218);
        let a = &mut self.array;
        let (mut i, mut j) = (1, 0);
        for _ in 0..NN.max(init_key.len()) {
            a[i] = (a[i] ^ (a[i - 1] ^ a[i - 1] >> 62).wrapping_mul(3935559000370003845)).wrapping_add(init_key[j]).wrapping_add(j as u64);
            i += 1;
            j += 1;
            if i >= NN { a[0] = a[NN - 1]; i = 1 }
            if j >= init_key.len() { j = 0 }
        }
        for _ in 0..NN - 1 {
            a[i] = (a[i] ^ (a[i - 1] ^ a[i - 1] >> 62).wrapping_mul(2862933555777941757)).wrapping_sub(i as u64);
            i += 1;
            if i >= NN { a[0] = a[NN - 1]; i = 1 }
        }
        a[0] = 1 << 63;
    }
    fn fraction(&mut self) -> f64 {
        if self.index >= NN {
            let a = &mut self.array;
            for i in 0..NN {
                let x = (a[i] & UM) | (a[(i + 1) % NN] & LM);
                a[i] = a[(i + MM) % NN] ^ x >> 1 ^ if x & 1 == 1 { MATRIX_A } else { 0 };
            }
            self.index = 0;
        }
        let mut x = self.array[self.index];
        self.index += 1;
        x ^= x >> 29 & 0x5555555555555555;
        x ^= x << 17 & 0x71D67FFFEDA60000;
        x ^= x << 37 & 0xFFF7EEE000000000;
        x ^= x >> 43;
        (x >> 11) as f64 * (1.0 / 9007199254740992.0)
    }
    fn gauss(&mut self, mean: f64, standardDeviation: f64) -> f64 {
        if self.secondAvailable {
            self.secondAvailable = false;
            return fma(standardDeviation, self.y, mean);
        }
        let (mut x, mut s);
        loop {
            x = fma(2.0, self.fraction(), -1.0);
            self.y = fma(2.0, self.fraction(), -1.0);
            s = fma(x, x, self.y * self.y);
            if s < 1.0 { break }
        }
        if s == 0.0 {
            x = 0.0;
            self.y = 0.0;
        } else {
            let factor = sqrt(-2.0 * log(s) / s);
            x *= factor;
            self.y *= factor;
        }
        self.secondAvailable = true;
        fma(standardDeviation, x, mean)
    }
}

static ESTADOS: Mutex<Vec<Estado>> = Mutex::new(Vec::new());
thread_local! { static theRandomChannel: Cell<usize> = const { Cell::new(0) }; }

fn estados() -> MutexGuard<'static, Vec<Estado>> {
    let mut e = ESTADOS.lock().unwrap_or_else(|e| e.into_inner());
    if e.is_empty() { inicializa(&mut e) }
    e
}
fn vacio(e: &mut Vec<Estado>) { e.resize(NUMrandom_numberOfChannels, Estado { array: [0; NN], index: NN + 1, secondAvailable: false, y: 0.0 }) }
fn inicializa(e: &mut Vec<Estado>) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static callInstance: AtomicU64 = AtomicU64::new(0);
    static ARRANQUE: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let ticksSince1969 = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros() as u64);
    // En lugar del tiempo desde el arranque, el transcurrido más una dirección aleatoria del proceso.
    let ticksSinceBoot = ARRANQUE.get_or_init(std::time::Instant::now).elapsed().as_nanos() as u64 ^ &ticksSince1969 as *const u64 as u64;
    vacio(e);
    for (ichan, estado) in e.iter_mut().enumerate() {
        let instancia = callInstance.fetch_add(1, Ordering::Relaxed) + 1;
        estado.init_by_array64(&[ticksSince1969, 7320321686725470078 + ichan as u64, CLAVES[ichan].0, CLAVES[ichan].1,
            std::process::id() as u64, ticksSinceBoot, 3642334578453 + instancia]);
    }
}
fn canal<T>(f: impl FnOnce(&mut Estado) -> T) -> T { f(&mut estados()[theRandomChannel.get()]) }

pub fn NUMrandom_initializeSafelyAndUnpredictably() { inicializa(&mut ESTADOS.lock().unwrap_or_else(|e| e.into_inner())) }
pub fn NUMrandom_initializeWithSeedUnsafelyButPredictably(seed: u64) {
    let mut e = ESTADOS.lock().unwrap_or_else(|e| e.into_inner());
    vacio(&mut e);
    let mut seed = seed;
    for (ichan, estado) in e.iter_mut().enumerate() { seed = estado.init_genrand64(seed.wrapping_add(ichan as u64)) }
}
pub fn NUMrandom_setChannel(channelNumber: i64) { theRandomChannel.set(channelNumber as usize) }
pub fn NUMrandom_useUserInterfaceChannel() { theRandomChannel.set(401) }
pub fn NUMrandom_useSpareChannel() { theRandomChannel.set(402) }
pub fn NUMrandom_getChannel() -> i64 { theRandomChannel.get() as i64 }

pub fn NUMrandomFraction() -> f64 { canal(Estado::fraction) }
pub fn NUMrandomUniform(lowest: f64, highest: f64) -> f64 { fma(highest - lowest, NUMrandomFraction(), lowest) }
pub fn NUMrandomInteger(lowest: i64, highest: i64) -> i64 {
    let v = highest.wrapping_sub(lowest).wrapping_add(1) as f64 * NUMrandomFraction();
    lowest.wrapping_add(if v >= 9223372036854775808.0 { i64::MIN } else { v as i64 })
}
pub fn NUMrandomBernoulli(probability: f64) -> bool { NUMrandomFraction() < probability }
pub fn NUMrandomBernoulli_real(probability: f64) -> f64 { NUMrandomBernoulli(probability) as u8 as f64 }
pub fn NUMrandomImax(vec: &[f64]) -> R<i64> {
    if let Some(i) = vec.iter().position(|v| *v < 0.0) { return throw(format!("Element {} is less than zero; cannot interpret as a probability.", i + 1)) }
    let total = crate::num::NUMsum(vec);
    if total == 0.0 { return throw("Cannot interpret a zero vector as probabilities.") }
    let cutOff = NUMrandomUniform(0.0, total);
    let mut sum = Largo::from(0.0);
    for (i, v) in vec.iter().enumerate() {
        sum += Largo::from(*v);
        if sum > cutOff { return Ok(i as i64 + 1) }
    }
    Ok(vec.len() as i64)
}
pub fn NUMrandomGauss(mean: f64, standardDeviation: f64) -> f64 { canal(|e| e.gauss(mean, standardDeviation)) }
/// Con una media indefinida Praat no acaba nunca; aquí el resultado es indefinido.
pub fn NUMrandomPoisson(mean: f64) -> f64 {
    if isundef(mean) { return undefined }
    if mean < 8.0 {
        // En Praat, `previousMean` empieza en -1 con `expMean` a cero: una media de -1 pedida antes que
        // ninguna otra no calcula exp (1) y cuenta hasta que el producto se anula.
        static OTRA_MEDIA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        use std::sync::atomic::Ordering::Relaxed;
        if mean != -1.0 { OTRA_MEDIA.store(true, Relaxed) }
        let expMean = if OTRA_MEDIA.load(Relaxed) { exp(-mean) } else { 0.0 };
        let (mut product, mut result) = (1.0, -1.0);
        loop {
            product *= NUMrandomFraction();
            result += 1.0;
            if product <= expMean { return result }
        }
    }
    let sqrtTwoMean = sqrt(2.0 * mean);
    let lnMean = log(mean);
    let lnMeanFactorial = NUMlnGamma(mean + 1.0);
    loop {
        let (mut result, mut tangent);
        loop {
            tangent = tan(crate::nummath::NUMpi * NUMrandomFraction());
            result = fma(tangent, sqrtTwoMean, mean);
            if result >= 0.0 { break }
        }
        result = floor(result);
        let probability = 0.9 * fma(tangent, tangent, 1.0) * exp(fma(result - mean, lnMean, lnMeanFactorial) - NUMlnGamma(result + 1.0));
        if NUMrandomFraction() <= probability { return result }
    }
}
/// La función de dispersión de Jenkins, carácter a carácter.
pub fn NUMhashString(string: &str) -> u32 {
    let mut hash = 0u32;
    for kar in string.chars().map(u32::from).take_while(|&k| k != 0) {
        for octeto in [kar >> 16 & 0xFF, kar >> 8 & 0xFF, kar & 0xFF] {
            hash = hash.wrapping_add(octeto);
            hash = hash.wrapping_add(hash << 10);
            hash ^= hash >> 6;
        }
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash.wrapping_add(hash << 15)
}

fn Stirling(y1: f64) -> f64 {
    let y2 = y1 * y1;
    (13860.0 - (462.0 - (132.0 - (99.0 - 140.0 / y2) / y2) / y2) / y2) / y1 / 166320.0
}
pub fn NUMrandomBinomial(p: f64, n: i64) -> i64 {
    if !(p >= 0.0 && p <= 1.0) || n < 0 { return -100000000 }
    if n == 0 { return 0 }
    let flipped = p > 0.5;
    let p = if flipped { 1.0 - p } else { p };
    let nd = n as f64;
    let q = 1.0 - p;
    let s = p / q;
    let np = nd * p;
    let ix = if np < 14.0 {
        let f0 = pow(q, nd);
        'fuera: loop {
            let mut f = f0;
            let mut u = NUMrandomUniform(0.0, 1.0);
            for ix in 0..=110i64 {
                if u < f { break 'fuera ix }
                u -= f;
                f *= s * (n - ix) as f64 / (ix as f64 + 1.0);
            }
        }
    } else {
        let ffm = np + p;
        let m = ffm as i64;
        let fm = m as f64;
        let xm = fm + 0.5;
        let npq = np * q;
        let p1 = floor(fma(2.195, sqrt(npq), -(4.6 * q))) + 0.5;
        let xl = xm - p1;
        let xr = xm + p1;
        let c = 0.134 + 20.5 / (15.3 + fm);
        let p2 = p1 * (1.0 + c + c);
        let al = (ffm - xl) / fma(-xl, p, ffm);
        let lambda_l = al * fma(0.5, al, 1.0);
        let ar = (xr - ffm) / (xr * q);
        let lambda_r = ar * fma(0.5, ar, 1.0);
        let p3 = p2 + c / lambda_l;
        let p4 = p3 + c / lambda_r;
        loop {
            let u = p4 * NUMrandomUniform(0.0, 1.0);
            let mut v = NUMrandomUniform(0.0, 1.0);
            let ix: i64;
            if u <= p1 {
                break (fma(-p1, v, xm) + u) as i64;
            } else if u <= p2 {
                let x = xl + (u - p1) / c;
                v = fma(v, c, 1.0) - fabs(x - xm) / p1;
                if v > 1.0 || v <= 0.0 { continue }
                ix = x as i64;
            } else if u <= p3 {
                let x = xl + log(v) / lambda_l;
                // (integer) −∞ es el mínimo, como en C.
                ix = x as i64;
                if ix < 0 { continue }
                v *= (u - p2) * lambda_l;
            } else {
                let x = xr - log(v) / lambda_r;
                // En C, un valor fuera de margen da INTEGER_MIN, que no supera a n.
                ix = if x >= 9223372036854775808.0 { i64::MIN } else { x as i64 };
                if ix > n { continue }
                v *= (u - p3) * lambda_r;
            }
            let k = (ix - m).abs();
            let (var, accept);
            if k <= 20 {
                let g = (n + 1) as f64 * s;
                let mut f = 1.0;
                var = v;
                if m < ix {
                    for i in m + 1..=ix { f *= g / i as f64 - s }
                } else if m > ix {
                    for i in ix + 1..=m { f /= g / i as f64 - s }
                }
                accept = f;
            } else {
                var = log(v);
                let kd = k as f64;
                if kd < npq / 2.0 - 1.0 {
                    let amaxp = kd / npq * (fma(kd, kd / 3.0 + 0.625, 1.0 / 6.0) / npq + 0.5);
                    let ynorm = -((k * k) as f64 / (2.0 * npq));
                    if var < ynorm - amaxp { break ix }
                    if var > ynorm + amaxp { continue }
                }
                let x1 = ix as f64 + 1.0;
                let w1 = (n - ix) as f64 + 1.0;
                let f1 = fm + 1.0;
                let z1 = nd + 1.0 - fm;
                accept = fma((ix - m) as f64, log(w1 * p / (x1 * q)), fma(xm, log(f1 / x1), ((n - m) as f64 + 0.5) * log(z1 / w1)))
                    + Stirling(f1) + Stirling(z1) - Stirling(x1) - Stirling(w1);
            }
            if var <= accept { break ix }
        }
    };
    if flipped { n - ix } else { ix }
}
pub fn NUMrandomBinomial_real(p: f64, n: i64) -> f64 { if !(p >= 0.0 && p <= 1.0) || n < 0 { undefined } else { NUMrandomBinomial(p, n) as f64 } }
pub fn NUMrandomWeibull(scale_lambda: f64, shape_k: f64) -> R<f64> {
    if !(scale_lambda > 0.0 && shape_k > 0.0) { return throw("NUMrandomWeibull: both arguments should be positive.") }
    let u = NUMrandomUniform(0.0, 1.0);
    Ok(scale_lambda * pow(-log(u), 1.0 / shape_k))
}
pub fn NUMrandomGamma(alpha: f64, beta: f64) -> R<f64> {
    if !(alpha > 0.0 && beta > 0.0) { return throw("NUMrandomGamma: both arguments should be positive.") }
    if alpha < 1.0 {
        let u = NUMrandomUniform(0.0, 1.0);
        return Ok(NUMrandomGamma(alpha + 1.0, beta)? * pow(u, 1.0 / alpha));
    }
    let d = alpha - 1.0 / 3.0;
    let c = (1.0 / 3.0) / sqrt(d);
    loop {
        let (mut x, mut v);
        loop {
            x = NUMrandomGauss(0.0, 1.0);
            v = fma(c, x, 1.0);
            if v > 0.0 { break }
        }
        v = v * v * v;
        let u = NUMrandomUniform(0.0, 1.0);
        if u < fma(-0.0331 * (x * x), x * x, 1.0) || log(u) < fma(0.5 * x, x, d * (1.0 - v + log(v))) { return Ok(d * v / beta) }
    }
}
