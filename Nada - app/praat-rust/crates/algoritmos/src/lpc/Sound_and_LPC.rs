// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Sound_and_LPC.cpp (David Weenink 1994-2026).
use super::LPC::{resize, LPC_createCompletelyInitialized};
use crate::comun::*;
use crate::dwtools::SoundFrames::*;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{LPC_Frame, Sound, LPC};

pub fn checkLPCAnalysisParameters_e(sound_dx: f64, sound_nx: integer, physicalAnalysisWidth: f64, predictionOrder: integer) -> R<()> {
    require(physicalAnalysisWidth <= sound_dx * sound_nx as f64, || "Your sound is shorter than two window lengths. Either your sound is too short or your window is too long.".into())?;
    let muestras = ifloor(physicalAnalysisWidth / sound_dx)?;
    require(muestras > predictionOrder, || format!("Analysis window duration too short. For a prediction order of {predictionOrder}, the analysis window duration should be greater than {} s. Please increase the analysis window duration or lower the prediction order.",
        praat_melder::ftoa::fixed(predictionOrder as f64 * sound_dx, 5)))
}
pub fn Sound_and_LPC_require_equalDomainsAndSamplingPeriods(me: &Sound, thee: &LPC) -> R<()> {
    require(me.xmin == thee.xmin && thee.xmax == me.xmax, || "The domains of the Sound and the LPC should be equal.".into())?;
    require(me.dx == thee.samplingPeriod, || "The sampling periods of the Sound and the LPC should be equal.".into())
}
fn Sound_to_LPC_common_e(me: &Sound, predictionOrder: integer, effectiveAnalysisWidth: f64, dt: f64, preEmphasisFrequency: f64) -> R<(Sound, LPC)> {
    let r = || {
        let w = getPhysicalAnalysisWidth(effectiveAnalysisWidth, kSound_windowShape::GAUSSIAN_2);
        checkLPCAnalysisParameters_e(me.dx, me.nx, w, predictionOrder)?;
        let mut sound = copia(me);
        if preEmphasisFrequency > 0.0 { Sound_preEmphasize_inplace(&mut sound, preEmphasisFrequency) }
        let (numberOfFrames, t1) = Sampled_shortTermAnalysis(&sound, "Sound", w, dt)?;
        let lpc = LPC_createCompletelyInitialized(sound.xmin, sound.xmax, numberOfFrames, dt, t1, predictionOrder, sound.dx);
        Ok((sound, lpc))
    };
    r().context(|| format!("{}: Sound and/or LPC not created from specification.", messageName(me)))
}
/// El bucle común de los `Sound_into_LPC_*`.
fn por_cuadros_de_sonido(me: &Sound, lpc: &mut LPC, effectiveAnalysisWidth: f64, haz: impl Fn(&[f64], integer, &mut LPC_Frame) -> R<()> + Sync) -> R<()> {
    Sound_and_LPC_require_equalDomainsAndSamplingPeriods(me, lpc)?;
    let salida = praat_objetos::clases::Sampled { dx: lpc.dx, x1: lpc.x1, nx: lpc.nx, ..Default::default() };
    por_cuadros(&mut lpc.d_frames, 40, || SoundFrames_create(me, &salida, effectiveAnalysisWidth, kSound_windowShape::GAUSSIAN_2, true, -1), |w, i, f| haz(w.getMonoSoundFrame(i)?, i, f))
}
fn fin(f: &mut LPC_Frame, a: &V1, numberOfCoefficients: integer) {
    resize(f, numberOfCoefficients);
    f.a.copy_from_slice(&a.0[1..=numberOfCoefficients as usize]);
}
fn soundFrameIntoLPCFrame_auto(x: &[f64], f: &mut LPC_Frame) {
    let order = f.nCoefficients as integer;
    let (mut a, mut r, mut rc) = (V1::zero(order + 1), V1::zero(order + 1), V1::zero(order + 1));
    let n = x.len();
    for i in 1..=order + 1 { let i0 = i as usize - 1; r[i] = NUMinner(&x[..n - i0], &x[i0..]) }
    if r[1] == 0.0 { f.gain = 0.0; return resize(f, 0) }
    a[1] = 1.0;
    rc[1] = -r[2] / r[1];
    a[2] = rc[1];
    let mut gain = fma(r[2], rc[1], r[1]);
    f.gain = gain;
    let mut i = 2;
    while i <= order {
        let mut s = Largo::from(0.0);
        for j in 1..=i { s += Largo::from(r[i - j + 2] * a[j]) }
        rc[i] = (-s / Largo::from(gain)).into();
        for j in 2..=i / 2 + 1 {
            let at = fma(rc[i], a[i - j + 2], a[j]);
            a[i - j + 2] = fma(rc[i], a[j], a[i - j + 2]);
            a[j] = at;
        }
        a[i + 1] = rc[i];
        gain = (Largo::from(gain) + Largo::from(rc[i]) * s).into();
        if gain <= 0.0 { break }
        f.gain = gain;
        i += 1;
    }
    fin(f, &a, i - 1)
}
pub fn Sound_into_LPC_auto(me: &Sound, lpc: &mut LPC, w: f64) -> R<()> { por_cuadros_de_sonido(me, lpc, w, |x, _, f| Ok(soundFrameIntoLPCFrame_auto(x, f))) }
fn soundFrameIntoLPCFrame_covar(soundFrame: &[f64], f: &mut LPC_Frame) {
    let (n, order) = (soundFrame.len() as integer, f.nCoefficients as integer);
    if order == 0 { return }
    let x = S1(soundFrame);
    let (mut a, mut b, mut grc, mut beta, mut cc) = (V1::zero(order + 1), V1::zero(order * (order + 1) / 2), V1::zero(order), V1::zero(order), V1::zero(order + 1));
    let (xi, xim1) = (part(x.0, order + 1, n), part(x.0, order, n - 1));
    let mut gain = NUMinner(xi, xi);
    cc[1] = NUMinner(xi, xim1);
    cc[2] = NUMinner(xim1, xim1);
    if gain == 0.0 { f.gain = gain; return resize(f, 0) }
    b[1] = 1.0;
    beta[1] = cc[2];
    a[1] = 1.0;
    grc[1] = -cc[1] / cc[2];
    a[2] = grc[1];
    gain = fma(grc[1], cc[1], gain);
    f.gain = gain;
    let mut i = 2;
    'fuera: while i <= order {
        for j in 1..=i {
            let t = fma(x[order - i + 1], x[order - i + j], cc[i - j + 1]);
            cc[i - j + 2] = fma(-x[n - i + 1], x[n - i + j], t);
        }
        cc[1] = NUMinner(part(x.0, order + 1 - i, n - i), part(x.0, order + 1, n));
        b[i * (i + 1) / 2] = 1.0;
        for j in 1..=i - 1 {
            if beta[j] < 0.0 { break 'fuera } else if beta[j] == 0.0 { continue }
            let mut gam = 0.0;
            for k in 1..=j { gam = fma(cc[k + 1], b[j * (j - 1) / 2 + k], gam) }
            gam /= beta[j];
            for k in 1..=j { b[i * (i - 1) / 2 + k] = fma(-gam, b[j * (j - 1) / 2 + k], b[i * (i - 1) / 2 + k]) }
        }
        beta[i] = 0.0;
        for j in 1..=i { beta[i] = fma(cc[j + 1], b[i * (i - 1) / 2 + j], beta[i]) }
        if beta[i] <= 0.0 { break }
        let mut s = 0.0;
        for j in 1..=i { s = fma(cc[j], a[j], s) }
        grc[i] = -s / beta[i];
        for j in 2..=i { a[j] = fma(grc[i], b[i * (i - 1) / 2 + j - 1], a[j]) }
        a[i + 1] = grc[i];
        s = grc[i] * grc[i] * beta[i];
        gain -= s;
        if gain <= 0.0 { break }
        f.gain = gain;
        i += 1;
    }
    fin(f, &a, i - 1)
}
pub fn Sound_into_LPC_covar(me: &Sound, lpc: &mut LPC, w: f64) -> R<()> { por_cuadros_de_sonido(me, lpc, w, |x, _, f| Ok(soundFrameIntoLPCFrame_covar(x, f))) }
pub fn soundFrameIntoLPCFrame_burg(soundFrame: &[f64], f: &mut LPC_Frame) {
    let (n, order, x) = (soundFrame.len() as integer, f.nCoefficients as integer, S1(soundFrame));
    // en Praat `a` sigue apuntando a la memoria completa aunque el cuadro se encoja
    let (mut a, mut aa) = (V1(std::mem::take(&mut f.a)), V1::zero(order));
    if n <= 2 {
        a[1] = -1.0;
        f.gain = if n == 2 { 0.5 * fma(x[1], x[1], x[2] * x[2]) } else { x[1] * x[1] };
        f.nCoefficients = 1;
    }
    let mut gain = NUMinner(x.0, x.0);
    if gain == 0.0 { f.gain = 0.0; return resize(f, 0) }
    let (mut b1, mut b2) = (V1(soundFrame.to_vec()), V1(soundFrame.to_vec()));
    b2.0.rotate_left(1);
    for i in 1..=order {
        let (p1, p2) = (part(&b1.0, 1, n - i), part(&b2.0, 1, n - i));
        let num = NUMinner(p1, p2);
        let denum = NUMinner(p1, p1) + NUMinner(p2, p2);
        if denum <= 0.0 { f.gain = 0.0; return resize(f, 0) }
        a[i] = 2.0 * num / denum;
        gain *= fma(-a[i], a[i], 1.0);
        for j in 1..=i - 1 { a[j] = fma(-a[i], aa[i - j], aa[j]) }
        if i < order {
            for j in 1..=i { aa[j] = a[j] }
            for j in 1..=n - i - 1 {
                b1[j] = fma(-aa[i], b2[j], b1[j]);
                b2[j] = fma(-aa[i], b1[j + 1], b2[j + 1]);
            }
        }
    }
    f.gain = gain;
    let nc = f.nCoefficients as usize;
    f.a = a.0;
    f.a.truncate(nc);
    for v in &mut f.a { *v = -*v }
}
pub fn Sound_into_LPC_burg(me: &Sound, lpc: &mut LPC, w: f64) -> R<()> { por_cuadros_de_sonido(me, lpc, w, |x, _, f| Ok(soundFrameIntoLPCFrame_burg(x, f))) }
fn soundFrameIntoLPCFrame_marple(soundFrame: &[f64], lf: &mut LPC_Frame, tol1: f64, tol2: f64) {
    let (mmax, n, x) = (lf.nCoefficients as integer, soundFrame.len() as integer, S1(soundFrame));
    let mut info = 0;
    let e0 = 2.0 * NUMsum2(x.0);
    lf.gain = 0.0;
    let mut m = 1;
    if e0 == 0.0 { return resize(lf, 0) }
    let mut a = V1(std::mem::take(&mut lf.a));
    let (mut c, mut dd, mut r) = (V1::zero(mmax + 1), V1::zero(mmax + 1), V1::zero(mmax + 1));
    let mut q1 = 1.0 / e0;
    let mut q2 = q1 * x[1];
    let (mut q, mut w) = (q1 * x[1] * x[1], q1 * x[n] * x[n]);
    let (mut v, mut u) = (q, w);
    let mut den = 1.0 - q - w;
    let (mut q4, mut q5, mut q6) = (1.0 / den, 1.0 - q, 1.0 - w);
    let mut h = q2 * x[n];
    let mut s = h;
    let mut gain = e0 * den;
    q1 = 1.0 / gain;
    c[1] = q1 * x[1];
    dd[1] = q1 * x[n];
    let mut s1 = 0.0;
    for k in 1..=n - 1 { s1 = fma(x[k + 1], x[k], s1) }
    r[1] = 2.0 * s1;
    a[1] = -q1 * r[1];
    gain *= fma(-a[1], a[1], 1.0);
    let mut al_final = false;
    while m < mmax {
        let eOld = gain;
        let (mut f, mut b) = (x[m + 1], x[n - m]);
        for k in 1..=m { f = fma(x[m + 1 - k], a[k], f); b = fma(x[n - m + k], a[k], b); }
        q1 = 1.0 / gain;
        q2 = q1 * f;
        let q3 = q1 * b;
        for k in (1..=m).rev() {
            c[k + 1] = fma(q2, a[k], c[k]);
            dd[k + 1] = dd[k] * q3 * a[k];
        }
        c[1] = q2;
        dd[1] = q3;
        let q7 = s * s;
        let mut y1 = f * f;
        let (y2, y3, y4) = (v * v, b * b, u * u);
        let mut y5 = 2.0 * h * s;
        q += fma(y1, q1, q4 * fma(v, y5, fma(y2, q6, q7 * q5)));
        w += fma(y3, q1, q4 * fma(u, y5, fma(y4, q5, q7 * q6)));
        h = 0.0; s = 0.0; u = 0.0; v = 0.0;
        for k in 0..=m {
            h = fma(x[n - m + k], c[k + 1], h);
            s = fma(x[n - k], c[k + 1], s);
            u = fma(x[n - k], dd[k + 1], u);
            v = fma(x[k + 1], c[k + 1], v);
        }
        q5 = 1.0 - q;
        q6 = 1.0 - w;
        den = fma(q5, q6, -(h * h));
        if den <= 0.0 { info = 2; al_final = true; break }
        q4 = 1.0 / den;
        q1 *= q4;
        let alf = 1.0 / fma(q1, fma(2.0 * h * f, b, fma(y1, q6, y3 * q5)), 1.0);
        gain *= alf;
        y5 = h * s;
        let mut c1 = q4 * fma(f, q6, b * h);
        let mut c2 = q4 * fma(b, q5, h * f);
        let c3 = q4 * fma(v, q6, y5);
        let c4 = q4 * fma(s, q5, v * h);
        let c5 = q4 * fma(s, q6, h * u);
        let c6 = q4 * fma(u, q5, y5);
        for k in 1..=m { a[k] = alf * fma(c2, dd[k + 1], fma(c1, c[k + 1], a[k])) }
        for k in 1..=m / 2 + 1 {
            s1 = c[k];
            let (s2, s3, s4) = (dd[k], c[m + 2 - k], dd[m + 2 - k]);
            c[k] += fma(c3, s3, c4 * s4);
            dd[k] += fma(c5, s3, c6 * s4);
            if m + 2 - k == k { continue }
            c[m + 2 - k] += fma(c3, s1, c4 * s2);
            dd[m + 2 - k] += fma(c5, s1, c6 * s2);
        }
        m += 1;
        c1 = x[n + 1 - m];
        c2 = x[m];
        let mut delta = 0.0;
        for k in (1..=m - 1).rev() {
            r[k + 1] = fma(-x[k], c2, fma(-x[n + 1 - k], c1, r[k]));
            delta = fma(r[k + 1], a[k], delta);
        }
        s1 = 0.0;
        for k in 1..=n - m { s1 = fma(x[k + m], x[k], s1) }
        r[1] = 2.0 * s1;
        delta += r[1];
        q2 = -delta / gain;
        a[m] = q2;
        for k in 1..=m / 2 {
            s1 = a[k];
            a[k] = fma(q2, a[m - k], a[k]);
            if k == m - k { continue }
            a[m - k] = fma(q2, s1, a[m - k]);
        }
        y1 = q2 * q2;
        gain *= 1.0 - y1;
        if y1 >= 1.0 { info = 3; break }
        if gain < e0 * tol1 { info = 4; break }
        if eOld - gain < eOld * tol2 { info = 5; break }
    }
    lf.a = a.0;
    if !al_final { resize(lf, m) }
    lf.gain = gain * 0.5;
    if !(info == 0 || info == 4 || info == 5) { resize(lf, m - 1) }
}
pub fn Sound_into_LPC_marple(me: &Sound, lpc: &mut LPC, w: f64, tol1: f64, tol2: f64) -> R<()> { por_cuadros_de_sonido(me, lpc, w, |x, _, f| Ok(soundFrameIntoLPCFrame_marple(x, f, tol1, tol2))) }

/// Lo que hace `structRobustLPCWorkspace :: inputFrameIntoOutputFrame`.
fn soundFrameAndLPCFrameIntoLPCFrame(soundFrame: &[f64], input: &LPC_Frame, output: &mut LPC_Frame, k_stdev: f64, itermax: integer, tol1: f64, wantLocation: bool) -> R<()> {
    let p = input.a.len();
    *output = input.clone();
    if p == 0 { return Ok(()) }
    let (mut iter, mut scale) = (0, 1e308);
    loop {
        let previousScale = scale;
        let mut error = soundFrame.to_vec();
        VECfilterInverse_inplace(&mut error, &output.a);
        let (location, s) = NUMstatistics_huber(&error, if wantLocation { None } else { Some(0.0) }, None, k_stdev, tol1, 5)?;
        scale = s;
        let weights: VEC = error.iter().map(|e| max(1.0, k_stdev * scale / fabs(e - location))).collect();
        let mut covar = MAT::zero(p, p);
        let mut cw = vec![0.0; p];
        for i in 1..=p {
            for j in i..=p {
                let mut cv1 = Largo::from(0.0);
                for k in p..soundFrame.len() { cv1 += Largo::from(soundFrame[k - j] * soundFrame[k - i] * weights[k]) }
                covar[(i, j)] = cv1.into();
                covar[(j, i)] = covar[(i, j)];
            }
            let mut cv2 = Largo::from(0.0);
            for k in p..soundFrame.len() { cv2 += Largo::from(soundFrame[k - i] * soundFrame[k] * weights[k]) }
            cw[i - 1] = -f64::from(cv2);
        }
        match SVD_createFromGeneralMatrix(&covar).and_then(|svd| SVD_solve(&svd, &cw)) {
            Ok(a) => output.a = a,
            Err(_) => { *output = input.clone(); return Ok(()) }
        }
        iter += 1;
        if !(iter < itermax && fabs(scale - previousScale) > max(tol1 * fabs(scale), NUMeps)) { return Ok(()) }
    }
}
pub fn LPC_and_Sound_into_LPC_robust(input: &LPC, sound: &Sound, output: &mut LPC, w: f64, k_stdev: f64, itermax: integer, tol: f64, wantlocation: bool) -> R<()> {
    Sound_and_LPC_require_equalDomainsAndSamplingPeriods(sound, output)?;
    Sampleds_requireEqualDomainsAndSampling(input, &messageName(input), output, &messageName(output))?;
    por_cuadros_de_sonido(sound, output, w, |x, i, f| soundFrameAndLPCFrameIntoLPCFrame(x, &input.d_frames[i as usize - 1], f, k_stdev, itermax, tol, wantlocation))
}
/// Con frecuencia de preénfasis 0 el énfasis es completo (factor 1), como en Praat.
pub fn LPC_and_Sound_to_LPC_robust(input: &LPC, inputSound: &Sound, w: f64, preEmphasisFrequency: f64, k_stdev: f64, itermax: integer, tol: f64, wantlocation: bool) -> R<LPC> {
    let r = || {
        Sound_and_LPC_require_equalDomainsAndSamplingPeriods(inputSound, input)?;
        let mut sound = copia(inputSound);
        if preEmphasisFrequency >= 0.0 { Sound_preEmphasize_inplace(&mut sound, preEmphasisFrequency) }
        let mut output = copia(input);
        LPC_and_Sound_into_LPC_robust(input, &sound, &mut output, w, k_stdev, itermax, tol, wantlocation)?;
        Ok(output)
    };
    r().context(|| format!("{} and {}: no LPC (robust) created.", messageName(input), messageName(inputSound)))
}
pub fn Sound_into_LPC_robust(me: &Sound, output: &mut LPC, w: f64, k_stdev: f64, itermax: integer, tol: f64, wantlocation: bool) -> R<()> {
    let mut intermediate = copia(output);
    Sound_into_LPC_auto(me, &mut intermediate, w)?;
    LPC_and_Sound_into_LPC_robust(&intermediate, me, output, w, k_stdev, itermax, tol, wantlocation)
}
fn a_LPC(me: &Sound, metodo: &str, predictionOrder: integer, w: f64, dt: f64, preEmphasisFrequency: f64, haz: impl Fn(&Sound, &mut LPC) -> R<()>) -> R<LPC> {
    let r = || { let (sound, mut lpc) = Sound_to_LPC_common_e(me, predictionOrder, w, dt, preEmphasisFrequency)?; haz(&sound, &mut lpc)?; Ok(lpc) };
    r().context(|| format!("{}: no LPC ({metodo}) created.", messageName(me)))
}
pub fn Sound_to_LPC_auto(me: &Sound, predictionOrder: integer, w: f64, dt: f64, preEmphasisFrequency: f64) -> R<LPC> { a_LPC(me, "auto", predictionOrder, w, dt, preEmphasisFrequency, |s, l| Sound_into_LPC_auto(s, l, w)) }
pub fn Sound_to_LPC_covar(me: &Sound, predictionOrder: integer, w: f64, dt: f64, preEmphasisFrequency: f64) -> R<LPC> { a_LPC(me, "covar", predictionOrder, w, dt, preEmphasisFrequency, |s, l| Sound_into_LPC_covar(s, l, w)) }
pub fn Sound_to_LPC_burg(me: &Sound, predictionOrder: integer, w: f64, dt: f64, preEmphasisFrequency: f64) -> R<LPC> { a_LPC(me, "burg", predictionOrder, w, dt, preEmphasisFrequency, |s, l| Sound_into_LPC_burg(s, l, w)) }
pub fn Sound_to_LPC_marple(me: &Sound, predictionOrder: integer, w: f64, dt: f64, preEmphasisFrequency: f64, tol1: f64, tol2: f64) -> R<LPC> {
    a_LPC(me, "marple", predictionOrder, w, dt, preEmphasisFrequency, |s, l| Sound_into_LPC_marple(s, l, w, tol1, tol2))
}
pub fn Sound_to_LPC_robust(me: &Sound, predictionOrder: integer, w: f64, dt: f64, preEmphasisFrequency: f64, k_stdev: f64, itermax: integer, tol: f64, wantlocation: bool) -> R<LPC> {
    a_LPC(me, "robust", predictionOrder, w, dt, preEmphasisFrequency, |s, l| Sound_into_LPC_robust(s, l, w, k_stdev, itermax, tol, wantlocation))
}
fn LPC_Frame_Sound_filter(me: &LPC_Frame, y: &mut [f64]) {
    let (a, n) = (S1(&me.a), y.len() as integer);
    let mut y = M1(y);
    for i in 1..=n { for j in 1..=(i - 1).min(me.nCoefficients as integer) { y[i] = fma(-a[j], y[i - j], y[i]) } }
}
pub fn LPC_Sound_filterInverse(me: &LPC, thee: &Sound) -> R<Sound> {
    let r = || {
        require(me.samplingPeriod == thee.dx, || "The sampling frequencies should be equal.".into())?;
        require(me.xmin == thee.xmin && thee.xmax == me.xmax, || "The domains of LPC and Sound should be equal.".into())?;
        let mut him = copia(thee);
        let sound = S1(thee.z.row(1));
        for isamp in 1..=thee.nx {
            let iframe = Sampled_xToNearestIndex(me, Sampled_indexToX(thee, isamp))?;
            let s = &mut him.z[(1, isamp as usize)];
            if iframe < 1 || iframe > me.nx { *s = 0.0; continue }
            let f = &me.d_frames[iframe as usize - 1];
            for i in 1..=(f.nCoefficients as integer).min(isamp - 1) { *s = fma(f.a[i as usize - 1], sound[isamp - i], *s) }
        }
        Ok(him)
    };
    r().context(|| format!("{}: not inverse filtered.", messageName(thee)))
}
pub fn LPC_Sound_filter(me: &LPC, thee: &Sound, useGain: bool) -> R<Sound> {
    let r = || {
        let (xmin, xmax) = (max(me.xmin, thee.xmin), min(me.xmax, thee.xmax));
        require(xmin < xmax, || format!("Domains of Sound [{},{}] and LPC [{},{}] should overlap.", d(thee.xmin), d(thee.xmax), d(me.xmin), d(me.xmax)))?;
        let mut him = if me.samplingPeriod != thee.dx { Sound_resample(thee, 1.0 / me.samplingPeriod, 50)? } else { copia(thee) };
        let ifirst = Sampled_xToHighIndex(&him, xmin)?.max(1);
        let ilast = Sampled_xToLowIndex(&him, xmax)?.min(him.nx);
        let tiempo = |him: &Sound, i| Sampled_indexToX(him, i);
        for isamp in ifirst..=ilast {
            let iframe = Sampled_xToNearestIndex(me, tiempo(&him, isamp))?;
            let mut y = M1(him.z.row_mut(1));
            if iframe < 1 || iframe > me.nx { y[isamp] = 0.0; continue }
            let f = &me.d_frames[iframe as usize - 1];
            for i in 1..=(f.nCoefficients as integer).min(isamp - 1) { y[isamp] = fma(-f.a[i as usize - 1], y[isamp - i], y[isamp]) }
        }
        let nx = him.nx;
        for i in (1..ifirst).chain(ilast + 1..=nx) { him.z[(1, i as usize)] = 0.0 }
        if useGain {
            let g = |i: integer| sqrt(me.d_frames[i as usize - 1].gain);
            for isamp in ifirst..=ilast {
                let real = Sampled_xToIndex(me, tiempo(&him, isamp));
                let left = ifloor(real)?;
                let right = left + 1;
                let phase = real - left as f64;
                let y = &mut him.z[(1, isamp as usize)];
                if right < 1 || left > me.nx { *y = 0.0 } else if right == 1 { *y *= g(1) * phase } else if left == me.nx { *y *= g(me.nx) * (1.0 - phase) }
                else { *y *= fma(phase, g(right), (1.0 - phase) * g(left)) }
            }
        }
        Ok(him)
    };
    r().context(|| format!("{}: not filtered.", messageName(thee)))
}
fn en_canales(me: &LPC, thee: &mut Sound, mut channel: integer, time: f64, haz: impl Fn(&LPC_Frame, &mut [f64])) -> R<()> {
    let iframe = clip(1, Sampled_xToNearestIndex(me, time)?, me.nx);
    if channel > thee.ny { channel = 1 }
    require(iframe > 0 && iframe <= me.nx, || format!("Frame should be in the range [1, {}].", me.nx))?;
    let f = &me.d_frames[iframe as usize - 1];
    for c in if channel > 0 { channel..=channel } else { 1..=thee.ny } { haz(f, thee.z.row_mut(c as usize)) }
    Ok(())
}
pub fn LPC_Sound_filterWithFilterAtTime_inplace(me: &LPC, thee: &mut Sound, channel: integer, time: f64) -> R<()> { en_canales(me, thee, channel, time, LPC_Frame_Sound_filter) }
pub fn LPC_Sound_filterWithFilterAtTime(me: &LPC, thee: &Sound, channel: integer, time: f64) -> R<Sound> {
    let mut him = copia(thee);
    LPC_Sound_filterWithFilterAtTime_inplace(me, &mut him, channel, time).context(|| format!("{}: not filtered.", messageName(thee)))?;
    Ok(him)
}
pub fn LPC_Sound_filterInverseWithFilterAtTime_inplace(me: &LPC, thee: &mut Sound, channel: integer, time: f64) -> R<()> { en_canales(me, thee, channel, time, |f, y| VECfilterInverse_inplace(y, &f.a)) }
pub fn LPC_Sound_filterInverseWithFilterAtTime(me: &LPC, thee: &Sound, channel: integer, time: f64) -> R<Sound> {
    let mut him = copia(thee);
    LPC_Sound_filterInverseWithFilterAtTime_inplace(me, &mut him, channel, time).context(|| format!("{}: not inverse filtered.", messageName(thee)))?;
    Ok(him)
}
