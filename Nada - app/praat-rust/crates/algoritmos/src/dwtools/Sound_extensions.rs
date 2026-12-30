// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_extensions.cpp (David Weenink 1993-2026): lo que no depende de la síntesis, el tono y la intensidad de fon/, que están en otro crate.
use crate::comun::*;
use crate::dwtools::SoundFrames::*;
use crate::fon::*;
use crate::fon3::*;
use praat_numeros::{numcomplex::gammaToneFilterResponseAtCentreFrequency, *};
use praat_objetos::clases::{PointProcess, Sound};
use praat_objetos::enums::{kSounds_convolve_scaling, kSounds_convolve_signalOutsideTimeDomain};

/// Vector_scale de fon/Vector.cpp.
pub fn Vector_scale(me: &mut Sound, scale: f64) -> R<()> {
    let extremum = NUMextremum_e_MAT(&me.z)?;
    if extremum != 0.0 { let k = scale / extremum; for x in &mut me.z.cells { *x *= k } }
    Ok(())
}
fn Sound_create2(minimumTime: f64, maximumTime: f64, samplingFrequency: f64) -> R<Sound> {
    Ok(Sound_create(1, minimumTime, maximumTime, iround((maximumTime - minimumTime) * samplingFrequency)?, 1.0 / samplingFrequency, minimumTime + 0.5 / samplingFrequency))
}
pub fn Sound_createHamming(windowDuration: f64, samplingFrequency: f64) -> R<Sound> {
    let mut me = Sound_createSimple(1, windowDuration, samplingFrequency).context(|| "Sound not created from Hamming function.".into())?;
    let w = me.z.row_mut(1);
    w.fill(1.0);
    windowShape_into_VEC(kSound_windowShape::HAMMING, w);
    Ok(me)
}
fn Sound_createToneComplex(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, firstFrequency: f64, numberOfComponents: integer, frequencyDistance: f64, mistunedComponent: integer, mistuningFraction: f64, scaleAmplitudes: bool) -> R<Sound> {
    (|| {
        let mut me = Sound_create2(minimumTime, maximumTime, samplingFrequency)?;
        let (dx, x1) = (me.dx, me.x1);
        for j in 1..=numberOfComponents {
            let fraction = if j == mistunedComponent { mistuningFraction } else { 0.0 };
            let w = NUM2pi * fma((j - 1) as f64 + fraction, frequencyDistance, firstFrequency);
            let delta = w * dx;
            let alpha = 2.0 * sin(delta / 2.0) * sin(delta / 2.0);
            let beta = sin(delta);
            let (mut sint, mut cost) = (sin(w * x1), cos(w * x1));
            let z = me.z.row_mut(1);
            z[0] += sint;
            for x in &mut z[1..] {
                let costd = cost - fma(alpha, cost, beta * sint);
                let sintd = sint - fma(alpha, sint, -(beta * cost));
                *x += sintd;
                cost = costd;
                sint = sintd;
            }
        }
        if scaleAmplitudes { Vector_scale(&mut me, 0.99996948)? }
        Ok(me)
    })().context(|| "Sound not created from tone complex.".into())
}
pub fn Sound_createSimpleToneComplex(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, firstFrequency: f64, mut numberOfComponents: integer, frequencyDistance: f64, scaleAmplitudes: bool) -> R<Sound> {
    if fma((numberOfComponents - 1) as f64, frequencyDistance, firstFrequency) > samplingFrequency / 2.0 { numberOfComponents = ifloor(1.0 + fma(0.5, samplingFrequency, -firstFrequency) / frequencyDistance)? }
    Sound_createToneComplex(minimumTime, maximumTime, samplingFrequency, firstFrequency, numberOfComponents, frequencyDistance, 0, 0.0, scaleAmplitudes)
}
pub fn Sound_createMistunedHarmonicComplex(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, firstFrequency: f64, mut numberOfComponents: integer, mistunedComponent: integer, mistuningFraction: f64, scaleAmplitudes: bool) -> R<Sound> {
    if fma((numberOfComponents - 1) as f64, firstFrequency, firstFrequency) > samplingFrequency / 2.0 { numberOfComponents = ifloor(1.0 + fma(0.5, samplingFrequency, -firstFrequency) / firstFrequency)? }
    Sound_createToneComplex(minimumTime, maximumTime, samplingFrequency, firstFrequency, numberOfComponents, firstFrequency, mistunedComponent, mistuningFraction, scaleAmplitudes)
}
pub fn Sound_createGammaTone(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, gamma: f64, frequency: f64, bandwidth: f64, initialPhase: f64, addition: f64, scaleAmplitudes: bool) -> R<Sound> {
    (|| {
        let mut me = Sound_create2(minimumTime, maximumTime, samplingFrequency)?;
        let dx = me.dx;
        for (i, z) in me.z.row_mut(1).iter_mut().enumerate() {
            let t = (i as f64 + 0.5) * dx;
            let f = frequency + addition / (NUM2pi * t);
            if f > 0.0 && f < samplingFrequency / 2.0 {
                *z = pow(t, gamma - 1.0) * exp(-NUM2pi * bandwidth * t) * cos(fma(NUM2pi * frequency, t, addition * log(t)) + initialPhase);
            }
        }
        if scaleAmplitudes { Vector_scale(&mut me, 0.99996948)? }
        Ok(me)
    })().context(|| "Sound not created from gammatone function.".into())
}
pub fn Sound_filterByGammaToneFilter4(me: &Sound, centre_frequency: f64, bandwidth: f64) -> R<Sound> { Sound_filterByGammaToneFilter(me, centre_frequency, bandwidth, 4.0, 0.0) }
/// Con varios canales solo se ajusta la amplitud del primero, como en Praat.
pub fn Sound_filterByGammaToneFilter(me: &Sound, centre_frequency: f64, bandwidth: f64, gamma: f64, initialPhase: f64) -> R<Sound> {
    (|| {
        let gammaTone = Sound_createGammaTone(me.xmin, me.xmax, 1.0 / me.dx, gamma, centre_frequency, bandwidth, initialPhase, 0.0, false)?;
        let mut thee = Sounds_convolve(me, &gammaTone, kSounds_convolve_scaling::INTEGRAL, kSounds_convolve_signalOutsideTimeDomain::ZERO)?;
        let r = gammaToneFilterResponseAtCentreFrequency(centre_frequency, bandwidth, gamma, initialPhase, me.xmax - me.xmin);
        let scale = 1.0 / fma(r.re, r.re, r.im * r.im).sqrt();
        for x in thee.z.row_mut(1) { *x *= scale }
        Ok(thee)
    })().context(|| "Sound not filtered by gammatone filter4.".into())
}
pub fn Sound_createShepardToneComplex(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, lowestFrequency: f64, numberOfComponents: integer, frequencyChange_st: f64, amplitudeRange_dB: f64, octaveShiftFraction: f64) -> R<Sound> {
    (|| {
        let n = numberOfComponents as f64;
        let highestFrequency = lowestFrequency * pow(2.0, n);
        let (lmax_db, lmin_db) = (0.0, 0.0 - fabs(amplitudeRange_dB));
        require(highestFrequency <= samplingFrequency / 2.0, || "The highest frequency you want to generate is above the Nyquist frequency. Choose a larger value for \"Sampling frequency\", or lower values for \"Number of components\" or \"Lowest frequency\".".into())?;
        require(octaveShiftFraction >= 0.0 && octaveShiftFraction < 1.0, || "Octave offset fraction should be greater or equal zero and smaller than one.".into())?;
        let (octaveTime, sweeptime) = if frequencyChange_st != 0.0 { let o = 12.0 / fabs(frequencyChange_st); (o, n * o) } else { (1e308, 1e308) };
        let mut me = Sound_create2(minimumTime, maximumTime, samplingFrequency)?;
        let (dx, x1) = (me.dx, me.x1);
        let a = frequencyChange_st / 12.0;
        for ifreq in 1..=numberOfComponents {
            let (b1, b2, tswitch) = if frequencyChange_st >= 0.0 { let b = (ifreq - 1) as f64 + octaveShiftFraction; (b, 0.0, (n - b) * octaveTime) }
                else { let b = ifreq as f64 - octaveShiftFraction; (b, n, b * octaveTime) };
            let (mut phase1, mut phasejm1) = (0.0, 0.0);
            for (j, z) in me.z.row_mut(1).iter_mut().enumerate() {
                let t = fma(j as f64, dx, x1);
                let tmod = t % sweeptime;
                let tone = if tmod <= tswitch { fma(a, tmod, b1) } else { fma(a, tmod - tswitch, b2) };
                let f = lowestFrequency * pow(2.0, tone);
                let theta = 2.0 * NUMpi * tone / n;
                let level = pow(10.0, (lmin_db + (lmax_db - lmin_db) * (1.0 - cos(theta)) / 2.0) / 20.0);
                let phasej = fma(2.0 * NUMpi * f, dx, phasejm1);
                if j == 0 { phase1 = phasej }
                *z = fma(level, sin(phasej - phase1), *z);
                phasejm1 = phasej;
            }
        }
        Vector_scale(&mut me, 0.99996948)?;
        Ok(me)
    })().context(|| "Sound not created from Shepard tone complex.".into())
}
pub fn Sound_createShepardTone(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, lowestFrequency: f64, numberOfComponents: integer, frequencyChange_st: f64, amplitudeRange: f64) -> R<Sound> {
    (|| {
        let scale = pow(2.0, numberOfComponents as f64);
        let maximumFrequency = lowestFrequency * scale;
        let lmin = pow(10.0, -amplitudeRange / 10.0);
        let ln2t0 = log(2.0) * frequencyChange_st / 12.0;
        let lnf1 = log(lowestFrequency + 1.0);
        let amplarg = NUM2pi / log((maximumFrequency + 1.0) / (lowestFrequency + 1.0));
        require(lowestFrequency <= 0.5 * samplingFrequency, || "Sound_createShepardTone: lowest frequency too high.".into())?;
        require(maximumFrequency <= 0.5 * samplingFrequency, || "Sound_createShepardTone: frequency of highest component too high.".into())?;
        let mut me = Sound_create2(minimumTime, maximumTime, samplingFrequency)?;
        let dx = me.dx;
        for (i, z) in me.z.row_mut(1).iter_mut().enumerate() {
            let t = (i as f64 + 0.5) * dx;
            let mut ft = lowestFrequency;
            let mut argt = if frequencyChange_st != 0.0 { let expt = exp(ln2t0 * t); ft *= expt; NUM2pi * lowestFrequency * (expt - 1.0) / ln2t0 } else { NUM2pi * ft * t };
            for _ in 0..numberOfComponents {
                while ft >= maximumFrequency { ft /= scale; argt /= scale }
                let amplitude = lmin + (1.0 - lmin) * (1.0 - cos(amplarg * (log(ft + 1.0) - lnf1))) / 2.0;
                *z = fma(amplitude, sin(argt), *z);
                ft *= 2.0;
                argt *= 2.0;
            }
        }
        Vector_scale(&mut me, 0.99996948)?;
        Ok(me)
    })().context(|| "Sound not created from Shepard tone.".into())
}
pub fn Sound_createPattersonWightmanTone(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, baseFrequency: f64, frequencyShiftRatio: f64, numberOfComponents: integer) -> R<Sound> {
    (|| {
        require(((numberOfComponents - 1) as f64 + frequencyShiftRatio) * baseFrequency <= samplingFrequency / 2.0, || "Frequency of one or more components too large.".into())?;
        let mut me = Sound_create2(minimumTime, maximumTime, samplingFrequency)?;
        let (dx, w0) = (me.dx, NUM2pi * baseFrequency);
        for (i, z) in me.z.row_mut(1).iter_mut().enumerate() {
            let t = (i as f64 + 0.5) * dx;
            *z = (1..=numberOfComponents).fold(0.0, |a, j| a + sin((j as f64 + frequencyShiftRatio) * w0 * t));
        }
        Vector_scale(&mut me, 0.99996948)?;
        Ok(me)
    })().context(|| "Sound not created from Patterson Wightman tone.".into())
}
pub fn Sound_createPlompTone(minimumTime: f64, maximumTime: f64, samplingFrequency: f64, baseFrequency: f64, frequencyFraction: f64, m: integer) -> R<Sound> {
    (|| {
        require(12.0 * (1.0 + frequencyFraction) * baseFrequency <= samplingFrequency / 2.0, || "Sound_createPlompTone: frequency of one or more components too large.".into())?;
        let w1 = NUM2pi * (1.0 - frequencyFraction) * baseFrequency;
        let w2 = NUM2pi * (1.0 + frequencyFraction) * baseFrequency;
        let mut me = Sound_create2(minimumTime, maximumTime, samplingFrequency)?;
        let dx = me.dx;
        for (i, z) in me.z.row_mut(1).iter_mut().enumerate() {
            let t = (i as f64 + 0.5) * dx;
            let a = (1..=m).fold(0.0, |a, j| a + sin(j as f64 * w1 * t));
            *z = (m + 1..=12).fold(a, |a, j| a + sin(j as f64 * w2 * t));
        }
        Vector_scale(&mut me, 0.99996948)?;
        Ok(me)
    })().context(|| "Sound not created from Plomp tone.".into())
}
pub fn Sound_power(me: &Sound) -> f64 { NUMsum2(me.z.row(1)).sqrt() * me.dx / (me.xmax - me.xmin) }
pub fn Sound_correlateParts(me: &Sound, mut tx: f64, mut ty: f64, duration: f64) -> R<f64> {
    if ty < tx { std::mem::swap(&mut tx, &mut ty) }
    let nbx = Sampled_xToNearestIndex(me, tx)?;
    let nby = Sampled_xToNearestIndex(me, ty)?;
    let ney = Sampled_xToNearestIndex(me, ty + duration)?;
    let increment = if nbx < 1 { 1 - nbx } else { 0 };
    let decrement = if ney > me.nx { ney - me.nx } else { 0 };
    let ns = ifloor(duration / me.dx)? - increment - decrement;
    if ns < 1 { return Ok(0.0) }
    let z = me.z.row(1);
    // La última muestra de `y` puede caer una más allá del sonido: Praat la lee fuera de la memoria.
    require(nby + increment + ns - 1 <= me.nx, || "The parts should lie within the sound.".into())?;
    let (x, y) = (part(z, nbx + increment, nbx + increment + ns - 1), part(z, nby + increment, nby + increment + ns - 1));
    let xm = x.iter().sum::<f64>() / ns as f64;
    let ym = y.iter().sum::<f64>() / ns as f64;
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for (x, y) in x.iter().zip(y) {
        let (xt, yt) = (x - xm, y - ym);
        sxx = fma(xt, xt, sxx);
        syy = fma(yt, yt, syy);
        sxy = fma(xt, yt, sxy);
    }
    let denum = sxx * syy;
    Ok(if denum > 0.0 { sxy / denum.sqrt() } else { 0.0 })
}
pub fn Sound_localPeak(me: &Sound, fromTime: f64, toTime: f64, reference: f64) -> R<f64> {
    let n1 = Sampled_xToNearestIndex(me, fromTime)?.max(1);
    let n2 = Sampled_xToNearestIndex(me, toTime)?.min(me.nx);
    let mut peak = -1e308;
    if fromTime <= toTime { for x in part(me.z.row(1), n1, n2) { let ds = fabs(x - reference); if ds > peak { peak = ds } } }
    Ok(peak)
}
pub fn Sound_to_PointProcess_getJumps(me: &Sound, channel: integer, minimumJump: f64, maximumDuration: f64) -> R<PointProcess> {
    (|| {
        require(channel >= 1 && channel <= me.ny, || format!("The channel number should be in the interval from 1 to {}.", me.ny))?;
        let mut thee = PointProcess::default();
        thee.xmin = me.xmin;
        thee.xmax = me.xmax;
        let intervalo = ifloor(maximumDuration / me.dx)?.max(1);
        let samples = me.z.row(channel as usize);
        let mut index = 1;
        while index < me.nx {
            let salto = (index + 1..=(index + intervalo).min(me.nx)).find(|k| fabs(samples[index as usize - 1] - samples[*k as usize - 1]) > minimumJump);
            if salto.is_some() { thee.t.push(Sampled_indexToX(me, index)) }
            index += salto.map_or(1, |k| k - index + 1);
        }
        thee.nt = thee.t.len() as integer;
        Ok(thee)
    })().context(|| format!("{}: no PointProcess created.", messageName(me)))
}
/// Los avisos de Praat (el fundido no se hace o queda incompleto) no se dan.
pub fn Sound_fade(me: &mut Sound, channel: integer, mut t: f64, fadeTime: f64, fadeOut: bool, fadeGlobal: bool) -> R<()> {
    let mut numberOfSamples = ifloor(fabs(fadeTime) / me.dx)?;
    let fadeIn = !fadeOut;
    require(channel >= 0 && channel <= me.ny, || format!("Invalid channel number: {channel}."))?;
    if t > me.xmax { t = me.xmax; if fadeIn { return Ok(()) } } else if t < me.xmin { t = me.xmin; if fadeOut { return Ok(()) } }
    let (t1, t2) = if fadeTime < 0.0 { (t + fadeTime, t) } else if fadeTime > 0.0 { (t, t + fadeTime) } else { return Ok(()) };
    let mut i0 = 0;
    let (iystart, iyend) = if channel == 0 { (1, me.ny) } else { (channel, channel) };
    let istart = Sampled_xToNearestIndex(me, t1)?.max(1);
    if istart >= me.nx { return Ok(()) }
    let iend = Sampled_xToNearestIndex(me, t2)?;
    if iend <= 1 { return Ok(()) }
    let iend = iend.min(me.nx);
    if iend - istart + 1 >= numberOfSamples { numberOfSamples = iend - istart + 1 } else if fadeTime < 0.0 { i0 = numberOfSamples - (iend - istart + 1) }
    let nx = me.nx;
    for c in iystart..=iyend {
        let z = me.z.row_mut(c as usize);
        for i in istart..=iend {
            let mut cosp = cos(NUMpi * (i0 + i - istart) as f64 / (numberOfSamples - 1) as f64);
            if fadeIn { cosp = -cosp }
            z[i as usize - 1] *= 0.5 * (1.0 + cosp);
        }
        if fadeGlobal { if fadeIn { part_mut(z, 1, istart - 1).fill(0.0) } else if iend < nx { part_mut(z, iend, nx).fill(0.0) } }
    }
    Ok(())
}
pub fn Sound_createFromWindowFunction(windowDuration: f64, samplingFrequency: f64, windowType: integer) -> R<Sound> {
    let mut me = Sound_createSimple(1, windowDuration, samplingFrequency).context(|| "Sound not created from window function.".into())?;
    let (dx, x1) = (me.dx, me.x1);
    for (i, z) in me.z.row_mut(1).iter_mut().enumerate() {
        let mut phase = fma(i as f64, dx, x1) / windowDuration;
        *z = match windowType {
            2 => fma(-0.46, cos(NUM2pi * phase), 0.54),
            3 => 1.0 - fabs(fma(2.0, phase, -1.0)),
            4 => { let u = fma(2.0, phase, -1.0); fma(-u, u, 1.0) }
            5 => 0.5 * (1.0 - cos(NUM2pi * phase)),
            6 => { let edge = exp(-12.0); phase -= 0.5; (exp(-48.0 * phase * phase) - edge) / (1.0 - edge) }
            _ => 1.0,
        };
    }
    Ok(me)
}
pub fn Sound_localAverage(me: &Sound, averagingInterval: f64, windowType: integer) -> R<Sound> {
    let windowDuration = if windowType == 6 { 2.0 * averagingInterval } else { averagingInterval };
    let mut thee = copia(me);
    let window = Sound_createFromWindowFunction(windowDuration, 1.0 / me.dx, windowType).context(|| format!("{}: no Sound (local average) created.", messageName(me)))?;
    let (n2, n2p, nx) = (window.nx / 2, (window.nx - 1) / 2, me.nx);
    if n2 < 1 { return Ok(thee) }
    let w = window.z.row(1);
    for k in 1..=me.ny as usize {
        let z = me.z.row(k);
        for i in 1..=nx {
            let (mut sum, mut wsum) = (Largo::from(0.0), Largo::from(0.0));
            let mut m = (n2 + 1 - i + 1).max(1);
            for j in (i - n2).max(1)..=(i + n2p).min(nx) {
                // Praat puede leer un elemento más allá de la ventana.
                let peso = w.get(m as usize - 1).copied().unwrap_or(0.0);
                sum += Largo::from(z[j as usize - 1] * peso);
                wsum += Largo::from(peso);
                m += 1;
            }
            thee.z[(k, i as usize)] = (sum / wsum).f64();
        }
    }
    Ok(thee)
}
pub fn Sound_createSlepian(windowDuration: f64, samplingFrequency: f64, halfBandwidth: f64) -> R<Sound> {
    (|| {
        let mut me = Sound_createSimple(1, windowDuration, samplingFrequency)?;
        me.z.cells = VEC_firstSlepianWindow(me.nx, samplingFrequency, halfBandwidth)?;
        Ok(me)
    })().context(|| "Sound not created from Slepian function.".into())
}
pub fn Sound_createSlepians(number: integer, windowDuration: f64, samplingFrequency: f64, halfBandwidth: f64) -> R<Sound> {
    (|| {
        let mut me = Sound_createSimple(number, windowDuration, samplingFrequency)?;
        me.z = getDiscreteProlateSpheroidalSequences(me.nx, halfBandwidth / samplingFrequency, number)?.eigenvectors;
        Ok(me)
    })().context(|| "Sound not created from Slepian functions.".into())
}
