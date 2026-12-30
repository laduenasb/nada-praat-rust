//! Las tablas de los filtros salen de gain_analysis.c con un script.
#![allow(non_snake_case, non_upper_case_globals, clippy::excessive_precision)]
use super::tipos::*;

pub const GAIN_NOT_ENOUGH_SAMPLES: i32 = -24601;
pub const GAIN_ANALYSIS_ERROR: i32 = 0;
pub const GAIN_ANALYSIS_OK: i32 = 1;
pub const INIT_GAIN_ANALYSIS_ERROR: i32 = 0;
pub const INIT_GAIN_ANALYSIS_OK: i32 = 1;
/// calibration value for 89dB
const PINK_REF: f64 = 64.82;
/// percentile which is louder than the proposed level
const RMS_PERCENTILE: f64 = 0.95;

#[rustfmt::skip]
static ABYule: [[Float_t; 21]; 9] = [
@YULE];
#[rustfmt::skip]
static ABButter: [[Float_t; 5]; 9] = [
@BUTTER];

/// input[e..] y output[s..] son los punteros de C; los dos leen hacia atrás.
fn filterYule(input: &[Float_t], e: usize, output: &mut [Float_t], s: usize, nSamples: usize, kernel: &[Float_t; 21]) {
    for n in 0..nSamples {
        let (i, o) = (&input[e + n - 10..], s + n - 10);
        let s00 = i[0] * kernel[0] + i[1] * kernel[1] + i[2] * kernel[2] + i[3] * kernel[3];
        let s01 = i[4] * kernel[4] + i[5] * kernel[5] + i[6] * kernel[6] + i[7] * kernel[7];
        let yG = i[8] * kernel[8] + i[9] * kernel[9];
        let yK = i[10] * kernel[10];
        let s1 = s00 + s01 + yG + yK;
        let x1 = output[o] * kernel[11] + output[o + 1] * kernel[12];
        let x5 = output[o + 2] * kernel[13] + output[o + 3] * kernel[14];
        let x9 = output[o + 4] * kernel[15] + output[o + 5] * kernel[16];
        let xD = output[o + 6] * kernel[17] + output[o + 7] * kernel[18];
        let xH = output[o + 8] * kernel[19] + output[o + 9] * kernel[20];
        let s2 = x1 + x5 + x9 + xD + xH;
        output[s + n] = s1 - s2;
    }
}
fn filterButter(input: &[Float_t], output: &mut [Float_t], s: usize, nSamples: usize, kernel: &[Float_t; 5]) {
    for n in s..s + nSamples {
        let s1 = input[n - 2] * kernel[0] + input[n - 1] * kernel[2] + input[n] * kernel[4];
        let s2 = output[n - 2] * kernel[1] + output[n - 1] * kernel[3];
        output[n] = s1 - s2;
    }
}

/// returns a INIT_GAIN_ANALYSIS_OK if successful, INIT_GAIN_ANALYSIS_ERROR if not
fn ResetSampleFrequency(rgData: &mut replaygain_t, samplefreq: i32) -> i32 {
    // zero out initial values, only first MAX_ORDER values
    rgData.linprebuf[..MAX_ORDER].fill(0.0);
    rgData.rinprebuf[..MAX_ORDER].fill(0.0);
    rgData.lstepbuf[..MAX_ORDER].fill(0.0);
    rgData.rstepbuf[..MAX_ORDER].fill(0.0);
    rgData.loutbuf[..MAX_ORDER].fill(0.0);
    rgData.routbuf[..MAX_ORDER].fill(0.0);
    let Some(k) = [48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000].iter().position(|&f| f == samplefreq) else { return INIT_GAIN_ANALYSIS_ERROR };
    rgData.freqindex = k as i32;
    rgData.sampleWindow = (samplefreq * RMS_WINDOW_TIME_NUMERATOR as i32 + RMS_WINDOW_TIME_DENOMINATOR as i32 - 1) / RMS_WINDOW_TIME_DENOMINATOR as i32;
    rgData.lsum = 0.0;
    rgData.rsum = 0.0;
    rgData.totsamp = 0;
    rgData.A.fill(0);
    INIT_GAIN_ANALYSIS_OK
}
pub fn InitGainAnalysis(rgData: &mut replaygain_t, samplefreq: i32) -> i32 {
    if ResetSampleFrequency(rgData, samplefreq) != INIT_GAIN_ANALYSIS_OK { return INIT_GAIN_ANALYSIS_ERROR; }
    rgData.linpre = MAX_ORDER; rgData.rinpre = MAX_ORDER;
    rgData.lstep = MAX_ORDER; rgData.rstep = MAX_ORDER;
    rgData.lout = MAX_ORDER; rgData.rout = MAX_ORDER;
    rgData.B.fill(0);
    INIT_GAIN_ANALYSIS_OK
}

/// La suma de cuadrados de C: primero el resto de dividir entre 4 y luego de cuatro en cuatro.
fn cuadrados(x: &[Float_t]) -> Float_t {
    let mut sum: Float_t = 0.0;
    let (resto, cuatros) = x.split_at(x.len() & 0x03);
    for &l in resto { sum += l * l; }
    for c in cuatros.chunks_exact(4) { sum += c[0] * c[0] + c[1] * c[1] + c[2] * c[2] + c[3] * c[3]; }
    sum
}

/// returns GAIN_ANALYSIS_OK if successful, GAIN_ANALYSIS_ERROR if not
pub fn AnalyzeSamples(rgData: &mut replaygain_t, left_samples: &[Float_t], right_samples: &[Float_t], num_samples: usize, num_channels: i32) -> i32 {
    if num_samples == 0 { return GAIN_ANALYSIS_OK; }
    let right_samples = match num_channels { 1 => left_samples, 2 => right_samples, _ => return GAIN_ANALYSIS_ERROR };
    let mut cursamplepos = 0usize;
    let mut batchsamples = num_samples as i64;
    let n = num_samples.min(MAX_ORDER);
    rgData.linprebuf[MAX_ORDER..MAX_ORDER + n].copy_from_slice(&left_samples[..n]);
    rgData.rinprebuf[MAX_ORDER..MAX_ORDER + n].copy_from_slice(&right_samples[..n]);
    let k = rgData.freqindex as usize;
    while batchsamples > 0 {
        let mut cursamples = batchsamples.min((rgData.sampleWindow - rgData.totsamp) as i64);
        let previas = cursamplepos < MAX_ORDER;
        if previas { cursamples = cursamples.min((MAX_ORDER - cursamplepos) as i64); }
        let (nc, t) = (cursamples as usize, rgData.totsamp as usize);
        {
            let (izq, der, e) = if previas { (&rgData.linprebuf[..], &rgData.rinprebuf[..], rgData.linpre + cursamplepos) } else { (left_samples, right_samples, cursamplepos) };
            filterYule(izq, e, &mut rgData.lstepbuf[..], rgData.lstep + t, nc, &ABYule[k]);
            filterYule(der, e, &mut rgData.rstepbuf[..], rgData.rstep + t, nc, &ABYule[k]);
        }
        filterButter(&rgData.lstepbuf[..], &mut rgData.loutbuf[..], rgData.lout + t, nc, &ABButter[k]);
        filterButter(&rgData.rstepbuf[..], &mut rgData.routbuf[..], rgData.rout + t, nc, &ABButter[k]);
        rgData.lsum += cuadrados(&rgData.loutbuf[rgData.lout + t..][..nc]) as f64;   // Get the squared values
        rgData.rsum += cuadrados(&rgData.routbuf[rgData.rout + t..][..nc]) as f64;
        batchsamples -= cursamples;
        cursamplepos += nc;
        rgData.totsamp += cursamples as i32;
        if rgData.totsamp == rgData.sampleWindow {   // Get the Root Mean Square (RMS) for this set of samples
            let val = STEPS_per_dB as f64 * 10.0 * ((rgData.lsum + rgData.rsum) / rgData.totsamp as f64 * 0.5 + 1.0e-37).log10();
            let ival = if val <= 0.0 { 0 } else { val as usize }.min(rgData.A.len() - 1);
            rgData.A[ival] += 1;
            rgData.lsum = 0.0; rgData.rsum = 0.0;
            let t = rgData.totsamp as usize;
            rgData.loutbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.routbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.lstepbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.rstepbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.totsamp = 0;
        }
        if rgData.totsamp > rgData.sampleWindow { return GAIN_ANALYSIS_ERROR; }   // somehow I really screwed up: Error in programming! Contact author about totsamp > sampleWindow
    }
    if num_samples < MAX_ORDER {
        rgData.linprebuf.copy_within(num_samples..MAX_ORDER, 0);
        rgData.rinprebuf.copy_within(num_samples..MAX_ORDER, 0);
        rgData.linprebuf[MAX_ORDER - num_samples..MAX_ORDER].copy_from_slice(&left_samples[..num_samples]);
        rgData.rinprebuf[MAX_ORDER - num_samples..MAX_ORDER].copy_from_slice(&right_samples[..num_samples]);
    } else {
        rgData.linprebuf[..MAX_ORDER].copy_from_slice(&left_samples[num_samples - MAX_ORDER..num_samples]);
        rgData.rinprebuf[..MAX_ORDER].copy_from_slice(&right_samples[num_samples - MAX_ORDER..num_samples]);
    }
    GAIN_ANALYSIS_OK
}

fn analyzeResult(Array: &[u32]) -> Float_t {
    let elems = Array.iter().fold(0u32, |s, &x| s.wrapping_add(x));
    if elems == 0 { return GAIN_NOT_ENOUGH_SAMPLES as Float_t; }
    let upper = (elems as f64 * (1.0 - RMS_PERCENTILE)).ceil() as u32;
    let mut sum = 0u32;
    let mut i = Array.len();
    while i > 0 {
        i -= 1;
        sum = sum.wrapping_add(Array[i]);
        if sum >= upper { break; }
    }
    PINK_REF as Float_t - i as Float_t / STEPS_per_dB as Float_t
}
pub fn GetTitleGain(rgData: &mut replaygain_t) -> Float_t {
    let retval = analyzeResult(&rgData.A[..]);
    for i in 0..rgData.A.len() {
        rgData.B[i] = rgData.B[i].wrapping_add(rgData.A[i]);
        rgData.A[i] = 0;
    }
    rgData.linprebuf[..MAX_ORDER].fill(0.0); rgData.lstepbuf[..MAX_ORDER].fill(0.0); rgData.loutbuf[..MAX_ORDER].fill(0.0);
    rgData.rinprebuf[..MAX_ORDER].fill(0.0); rgData.rstepbuf[..MAX_ORDER].fill(0.0); rgData.routbuf[..MAX_ORDER].fill(0.0);
    rgData.totsamp = 0;
    rgData.lsum = 0.0; rgData.rsum = 0.0;
    retval
}
