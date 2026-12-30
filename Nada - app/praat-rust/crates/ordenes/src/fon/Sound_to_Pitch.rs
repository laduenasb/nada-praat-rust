// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_to_Pitch.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función integer_to_double_a; instrucción: esperaba ; y hay: ) { const double * const amp = & my z [ channel ]; nombre AC_HANNING; nombre FCC_NORMAL; nombre amp; nombre i; índice en Op:f64
pub fn Sound_into_PitchFrame(me: &Sound, pitchFrame: &mut Pitch_Frame, t: f64, pitchFloor: f64, maxnCandidates: i64, method: i64, voicingThreshold: f64, octaveCost: f64, fftTable: &praat_numeros::fft::NUMFourierTable, dt_window: f64, nsamp_window: i64, halfnsamp_window: i64, maximumLag: i64, nsampFFT: i64, nsamp_period: i64, halfnsamp_period: i64, brent_ixmax: i64, brent_depth: i64, globalPeak: f64, frame: &mut MAT, ac: &mut [f64], window: &[f64], windowR: &[f64], r: &mut [f64], imax: &mut [i64], localMean: &mut [f64]) -> R<()> {
    let leftSample = Sampled_xToLowIndex(me, t)?;
    let rightSample = leftSample + 1;
    let mut startSample = 0;
    let mut endSample = 0;
    for channel in 1..=me.ny {
        startSample = rightSample - nsamp_period;
        endSample = leftSample + nsamp_period;
        localMean[u(channel)] = 0.0;
        for i in startSample..=endSample {
            localMean[u(channel)] += me.z[p(channel, i)];
        }
        localMean[u(channel)] /= (2 * nsamp_period) as f64;
        startSample = rightSample - halfnsamp_window;
        endSample = leftSample + halfnsamp_window;
        if method < FCC_NORMAL {
            let mut j = 1;
            let mut i = startSample;
            while j <= nsamp_window {
                frame[p(channel, j)] = (me.z[p(channel, { i += 1; i - 1 })] - localMean[u(channel)]) * window[u(j)];
                j += 1;
            }
            for j in nsamp_window + 1..=nsampFFT {
                frame[p(channel, j)] = 0.0;
            }
        } else {
            let mut j = 1;
            let mut i = startSample;
            while j <= nsamp_window {
                frame[p(channel, j)] = me.z[p(channel, { i += 1; i - 1 })] - localMean[u(channel)];
                j += 1;
            }
        }
    }
    let mut localPeak = 0.0;
    if { startSample = halfnsamp_window + 1 - halfnsamp_period; startSample } < 1 {
        startSample = 1;
    }
    if { endSample = halfnsamp_window + halfnsamp_period; endSample } > nsamp_window {
        endSample = nsamp_window;
    }
    for channel in 1..=me.ny {
        for j in startSample..=endSample {
            let value = fabs(frame[p(channel, j)]);
            if value > localPeak {
                localPeak = value;
            }
        }
    }
    pitchFrame.intensity = (if localPeak > globalPeak { 1.0 } else { localPeak / globalPeak });
    if method >= FCC_NORMAL {
        let startTime = fma(-0.5, (1.0 / pitchFloor + dt_window), t);
        let mut localSpan = maximumLag + nsamp_window;
        if { startSample = Sampled_xToLowIndex(me, startTime)?; startSample } < 1 {
            startSample = 1;
        }
        if localSpan > me.nx + 1 - startSample {
            localSpan = me.nx + 1 - startSample;
        }
        let localMaximumLag = localSpan - nsamp_window;
        let mut offset = startSample - 1;
        let mut sumx2 = Largo::from(0.0);
        for channel in 1..=me.ny {
            let amp = &me.z.row(channel as usize)[offset as usize..];
            for i in 1..=nsamp_window {
                let mut x = amp[u(i)] - localMean[u(channel)];
                sumx2 += Largo::from(x * x);
            }
        }
        let mut sumy2 = sumx2;
        r[(nsamp_window + (0)) as usize] = 1.0;
        // x e y son double. Se redondea el producto antes de sumarlo a longdouble.
        let n = nsamp_window as usize;
        let mut productos = vec![0.0; n * me.ny as usize];
        for i in 1..=localMaximumLag {
            for channel in 1..=me.ny {
                let amp = &me.z.row(channel as usize)[offset as usize..];
                let media = localMean[u(channel)];
                let y0 = amp[u(i)] - media;
                let yZ = amp[u(i + nsamp_window)] - media;
                sumy2 += Largo::from(fma(yZ, yZ, -(y0 * y0)));
                let out = &mut productos[u(channel) * n..][..n];
                let y = &amp[i as usize..][..n];
                for j in 0..n { out[j] = (amp[j] - media) * (y[j] - media); }
            }
            let product = suma_productos(&productos);
            let x2y2 = sumx2.f64() * sumy2.f64();
            r[(nsamp_window + (i)) as usize] = (if x2y2 <= 0.0 { 0.0 } else { product / sqrt(x2y2) });
            r[(nsamp_window + (-i)) as usize] = r[(nsamp_window + (i)) as usize];
        }
    } else {
        for i in 1..=nsampFFT {
            ac[u(i)] = 0.0;
        }
        for channel in 1..=me.ny {
            NUMfft_forward(fftTable, &mut frame.row_mut(channel as usize)[..fftTable.n as usize]);
            ac[u(1)] = fma(frame[p(channel, 1)], frame[p(channel, 1)], ac[u(1)]);
            let mut i = 2;
            while i < nsampFFT {
                ac[u(i)] += fma(frame[p(channel, i)], frame[p(channel, i)], frame[p(channel, i + 1)] * frame[p(channel, i + 1)]);
                i += 2;
            }
            ac[u(nsampFFT)] = fma(frame[p(channel, nsampFFT)], frame[p(channel, nsampFFT)], ac[u(nsampFFT)]);
        }
        NUMfft_backward(fftTable, ac);
        r[(nsamp_window + (0)) as usize] = 1.0;
        for i in 1..=brent_ixmax {
            r[(nsamp_window + (i)) as usize] = ac[u(i + 1)] / (ac[u(1)] * windowR[u(i + 1)]);
            r[(nsamp_window + (-i)) as usize] = r[(nsamp_window + (i)) as usize];
        }
    }
    pitchFrame.nCandidates = 1;
    pitchFrame.candidates.resize_with(pitchFrame.nCandidates as usize, Default::default);
    pitchFrame.candidates[u(1)].frequency = 0.0;
    pitchFrame.candidates[u(1)].strength = 0.0;
    if localPeak == 0.0 {
        return Ok(());
    }
    imax[u(1)] = 0;
    for i in 2..min(maximumLag, brent_ixmax) {
        if r[(nsamp_window + (i)) as usize] > 0.5 * voicingThreshold && r[(nsamp_window + (i)) as usize] > r[(nsamp_window + (i - 1)) as usize] && r[(nsamp_window + (i)) as usize] >= r[(nsamp_window + (i + 1)) as usize] {
            let mut place = 0;
            let dr = 0.5 * (r[(nsamp_window + (i + 1)) as usize] - r[(nsamp_window + (i - 1)) as usize]);
            let d2r = (r[(nsamp_window + (i)) as usize] - r[(nsamp_window + (i - 1)) as usize]) + (r[(nsamp_window + (i)) as usize] - r[(nsamp_window + (i + 1)) as usize]);
            let frequencyOfMaximum = 1.0 / me.dx / (i as f64 + dr / d2r);
            let mut offset = -brent_ixmax - 1;
            let mut strengthOfMaximum = NUM_interpolate_sinc(&r[(nsamp_window - brent_ixmax) as usize..=(nsamp_window + brent_ixmax) as usize], 1.0 / me.dx / frequencyOfMaximum - offset as f64, 30);
            if strengthOfMaximum > 1.0 {
                strengthOfMaximum = 1.0 / strengthOfMaximum;
            }
            if pitchFrame.nCandidates < maxnCandidates {
                pitchFrame.nCandidates += 1;
    pitchFrame.candidates.resize_with(pitchFrame.nCandidates as usize, Default::default);
                place = pitchFrame.nCandidates;
            } else {
                let mut weakest = 2.0;
                for iweak in 2..=maxnCandidates {
                    let localStrength = fma(-octaveCost, NUMlog2(pitchFloor / pitchFrame.candidates[u(iweak)].frequency), pitchFrame.candidates[u(iweak)].strength);
                    if localStrength < weakest {
                        weakest = localStrength;
                        place = iweak;
                    }
                }
                if fma(-octaveCost, NUMlog2(pitchFloor / frequencyOfMaximum), strengthOfMaximum) <= weakest {
                    place = 0;
                }
            }
            if place != 0 {
                pitchFrame.candidates[u(place)].frequency = frequencyOfMaximum;
                pitchFrame.candidates[u(place)].strength = strengthOfMaximum;
                imax[u(place)] = i;
            }
        }
    }
    for i in 2..=pitchFrame.nCandidates {
        if method != AC_HANNING || pitchFrame.candidates[u(i)].frequency > 0.0 / me.dx {
            let mut xmid = 0.0;
            let mut ymid = 0.0;
            let offset = -brent_ixmax - 1;
            ymid = NUMimproveMaximum(&r[(nsamp_window - brent_ixmax) as usize..=(nsamp_window + brent_ixmax) as usize], imax[u(i)] - offset, if pitchFrame.candidates[u(i)].frequency > 0.3 / me.dx { NUM_PEAK_INTERPOLATE_SINC700 } else { brent_depth }, &mut xmid);
            xmid += offset as f64;
            pitchFrame.candidates[u(i)].frequency = 1.0 / me.dx / xmid;
            if ymid > 1.0 {
                ymid = 1.0 / ymid;
            }
            pitchFrame.candidates[u(i)].strength = ymid;
        }
    }
    Ok(())
}
// REVISAR: nombre AC_GAUSS; nombre AC_HANNING; nombre FCC_ACCURATE; nombre FCC_NORMAL; nombre Melder_debug
pub fn Sound_to_Pitch_any(me: &Sound, method: i64, mut periodsPerWindow: f64, mut dt: f64, pitchFloor: f64, mut pitchCeiling: f64, mut maxnCandidates: i64, silenceThreshold: f64, voicingThreshold: f64, octaveCost: f64, octaveJumpCost: f64, voicedUnvoicedCost: f64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let mut t1 = 0.0;
        let mut numberOfFrames = 0;
        let mut nsampFFT = 0;
        let mut interpolation_depth = 0.0;
        let mut brent_ixmax = 0;
        let mut brent_depth = 0;
        let mut globalPeak = 0.0;
        if (maxnCandidates as f64) < pitchCeiling / pitchFloor {
            maxnCandidates = Melder_ifloor(pitchCeiling / pitchFloor)?;
        }
        if dt <= 0.0 {
            dt = periodsPerWindow / pitchFloor / 4.0;
        }
        match method {
            AC_HANNING => {
                brent_depth = NUM_PEAK_INTERPOLATE_SINC70;
                interpolation_depth = 0.5;
            }
            AC_GAUSS => {
                periodsPerWindow *= 2.0;
                brent_depth = NUM_PEAK_INTERPOLATE_SINC700;
                interpolation_depth = 0.25;
            }
            FCC_NORMAL => {
                brent_depth = NUM_PEAK_INTERPOLATE_SINC70;
                interpolation_depth = 1.0;
            }
            FCC_ACCURATE => {
                brent_depth = NUM_PEAK_INTERPOLATE_SINC700;
                interpolation_depth = 1.0;
            }
            _ => {}
        }
        let duration = me.dx * me.nx as f64;
        if pitchFloor < periodsPerWindow / duration {
            return throw(format!("To analyse this Sound, “pitch floor” must not be less than {} Hz.", d(periodsPerWindow / duration)));
        }
        let nsamp_period = Melder_ifloor(1.0 / me.dx / pitchFloor)?;
        let halfnsamp_period = nsamp_period / 2 + 1;
        Melder_clipRight(&mut pitchCeiling, 0.5 / me.dx);
        let dt_window = periodsPerWindow / pitchFloor;
        let mut nsamp_window = Melder_ifloor(dt_window / me.dx)?;
        let halfnsamp_window = nsamp_window / 2 - 1;
        if halfnsamp_window < 2 {
            return throw("Analysis window too short.");
        }
        nsamp_window = halfnsamp_window * 2;
        let minimumLag = max(2, Melder_ifloor(1.0 / me.dx / pitchCeiling)?);
        let maximumLag = min(Melder_ifloor(nsamp_window as f64 / periodsPerWindow)? + 2, nsamp_window);
        (|| -> R<()> {
            Sampled_shortTermAnalysis(me, if method >= FCC_NORMAL { 1.0 / pitchFloor + dt_window } else { dt_window }, dt, &mut numberOfFrames, &mut t1)
        })().map_err(|_| MelderError("The pitch analysis would give zero pitch frames.".into()))?;
        let mut thee = Pitch_create(me.xmin, me.xmax, numberOfFrames, dt, t1, pitchCeiling, maxnCandidates)?;
        for iframe in 1..=numberOfFrames {
            let pitchFrame = &mut thee.frames[u(iframe)];
            Pitch_Frame_init(pitchFrame, maxnCandidates);
        }
        globalPeak = 0.0;
        for ichan in 1..=me.ny {
            let mean = NUMmean(me.z.row(ichan as usize));
            for i in 1..=me.nx {
                let value = fabs(me.z[p(ichan, i)] - mean);
                if value > globalPeak {
                    globalPeak = value;
                }
            }
        }
        if globalPeak == 0.0 {
            return Ok(thee);
        }
        let mut window: Vec<f64> = Default::default();
        let mut windowR: Vec<f64> = Default::default();
        if method >= FCC_NORMAL {
            nsampFFT = 0;
            brent_ixmax = Melder_ifloor(nsamp_window as f64 * interpolation_depth)?;
        } else {
            nsampFFT = 1;
            while (nsampFFT as f64) < nsamp_window as f64 * (1.0 + interpolation_depth) {
                nsampFFT *= 2;
            }
            windowR.resize(nsampFFT as usize, 0.0);
            window.resize(nsamp_window as usize, 0.0);
            let mut fftTable = praat_numeros::fft::NUMFourierTable_create(nsampFFT);
            if method == AC_GAUSS {
                let imid = 0.5 * (nsamp_window + 1) as f64;
                let edge = exp(-12.0);
                for i in 1..=nsamp_window {
                    window[u(i)] = (exp(-48.0 * (i as f64 - imid) * (i as f64 - imid) / (nsamp_window + 1) as f64 / (nsamp_window + 1) as f64) - edge) / (1.0 - edge);
                }
            } else {
                for i in 1..=nsamp_window {
                    window[u(i)] = fma(-0.5, cos(NUM2pi * i as f64 / (nsamp_window + 1) as f64), 0.5);
                }
            }
            for i in 1..=nsamp_window {
                windowR[u(i)] = window[u(i)];
            }
            NUMfft_forward(&fftTable, &mut windowR);
            windowR[u(1)] *= windowR[u(1)];
            let mut i = 2;
            while i < nsampFFT {
                windowR[u(i)] = fma(windowR[u(i)], windowR[u(i)], windowR[u(i + 1)] * windowR[u(i + 1)]);
                windowR[u(i + 1)] = 0.0;
                i += 2;
            }
            windowR[u(nsampFFT)] *= windowR[u(nsampFFT)];
            NUMfft_backward(&fftTable, &mut windowR);
            for i in 2..=nsamp_window {
                windowR[u(i)] /= windowR[u(1)];
            }
            windowR[u(1)] = 1.0;
            brent_ixmax = Melder_ifloor(nsamp_window as f64 * interpolation_depth)?;
        }
        let _progreso = praat_melder::progreso::Progreso::nuevo("Sound to Pitch...")?;
        {
            // MelderThread_PARALLEL (numberOfFrames, 5): cada hilo con su espacio de trabajo.
            let (x1, dx) = (thee.x1, thee.dx);
            let traza = praat_melder::hilos::ajustes().traceThreads;
            if traza { Melder_casual("channel frame time pitch"); }
            praat_algoritmos::comun::por_cuadros(&mut thee.frames, 5, || {
                let mut frame: MAT = Default::default();
                let mut fftTable = praat_numeros::fft::NUMFourierTable_create(1);
                let mut ac: Vec<f64> = Default::default();
                if method >= FCC_NORMAL {
                    frame = MAT::zero((me.ny) as usize, (nsamp_window) as usize);
                } else {
                    fftTable = praat_numeros::fft::NUMFourierTable_create(nsampFFT);
                    frame = MAT::zero((me.ny) as usize, (nsampFFT) as usize);
                    ac = vec![0.0; (nsampFFT) as usize];
                }
                let mut rbuffer = vec![0.0; (2 * nsamp_window + 1) as usize];
                let mut imax = vec![0; (maxnCandidates) as usize];
                let mut localMean = vec![0.0; (me.ny) as usize];
                Ok((frame, fftTable, ac, rbuffer, imax, localMean))
            }, |(frame, fftTable, ac, rbuffer, imax, localMean), iframe, pitchFrame| {
                praat_melder::progreso::analizados("Sound to Pitch", numberOfFrames, 0.1, 0.8)?;
                let time = fma((iframe - 1) as f64, dx, x1);
                Sound_into_PitchFrame(me, pitchFrame, time, pitchFloor, maxnCandidates, method, voicingThreshold, octaveCost, fftTable, dt_window, nsamp_window, halfnsamp_window, maximumLag, nsampFFT, nsamp_period, halfnsamp_period, brent_ixmax, brent_depth, globalPeak, frame, ac, &window, &windowR, rbuffer, imax, localMean)?;
                if traza {
                    let canal = praat_numeros::numrandom::NUMrandom_getChannel();
                    let frecuencia = pitchFrame.candidates[0].frequency;
                    Melder_casual(&format!("{canal} {iframe} {} {}", d(time), d(frecuencia)));
                }
                Ok(())
            })?;
        }
        praat_melder::progreso::avisa(0.95, "Sound to Pitch: path finder")?;
        Pitch_pathFinder(&mut thee, silenceThreshold, voicingThreshold, octaveCost, octaveJumpCost, voicedUnvoicedCost, pitchCeiling, (if Melder_debug == 31 { true } else { false }) as i64)?;
        Ok(thee)
    })().context(|| format!("{}: pitch analysis not performed.", messageName(me)))
}
pub fn Sound_to_Pitch(me: &Sound, timeStep: f64, pitchFloor: f64, pitchCeiling: f64) -> R<Pitch> {
    Ok(Sound_to_Pitch_rawAc(me, timeStep, pitchFloor, pitchCeiling, 15, false, 0.03, 0.45, 0.01, 0.35, 0.14)?)
}
pub fn Sound_to_Pitch_rawAc(me: &Sound, timeStep: f64, pitchFloor: f64, pitchCeiling: f64, maxnCandidates: i64, veryAccurate: bool, silenceThreshold: f64, voicingThreshold: f64, octaveCost: f64, octaveJumpCost: f64, voicedUnvoicedCost: f64) -> R<Pitch> {
    Ok(Sound_to_Pitch_any(me, veryAccurate as i64, 3.0, timeStep, pitchFloor, pitchCeiling, maxnCandidates, silenceThreshold, voicingThreshold, octaveCost, octaveJumpCost, voicedUnvoicedCost)?)
}
pub fn Sound_to_Pitch_rawCc(me: &Sound, timeStep: f64, pitchFloor: f64, pitchCeiling: f64, maxnCandidates: i64, veryAccurate: bool, silenceThreshold: f64, voicingThreshold: f64, octaveCost: f64, octaveJumpCost: f64, voicedUnvoicedCost: f64) -> R<Pitch> {
    Ok(Sound_to_Pitch_any(me, 2 + veryAccurate as i64, 1.0, timeStep, pitchFloor, pitchCeiling, maxnCandidates, silenceThreshold, voicingThreshold, octaveCost, octaveJumpCost, voicedUnvoicedCost)?)
}
pub fn Sound_to_Pitch_filteredAc(me: &Sound, timeStep: f64, pitchFloor: f64, pitchTop: f64, maxnCandidates: i64, veryAccurate: bool, attenuationAtTop: f64, silenceThreshold: f64, voicingThreshold: f64, octaveCost: f64, octaveJumpCost: f64, voicedUnvoicedCost: f64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let lowPassCutoffFrequency = pitchTop / NUMsqrt_e(-2.0 * log(attenuationAtTop))?;
        let mut thee = copia(me);
        if me.ny == 1 {
            let mut spec = Sound_to_Spectrum(me, true)?;
            for ibin in 1..=spec.nx {
                let mut frequency = Sampled_indexToX(&spec, ibin);
                let mut factor = exp(-0.5 * sqr(frequency / lowPassCutoffFrequency));
                spec.z[p(1, ibin)] *= factor;
                spec.z[p(2, ibin)] *= factor;
            }
            let mut him = Spectrum_to_Sound(&spec)?;
            let nx = thee.nx; asigna(thee.z.row_mut(1 as usize), part(him.z.row(1), 1, nx));
        } else {
            for ichan in 1..=me.ny {
                let channel = Sound_extractChannel(me, ichan)?;
                let mut spec = Sound_to_Spectrum(&channel, true)?;
                for ibin in 1..=spec.nx {
                    let frequency = Sampled_indexToX(&spec, ibin);
                    let factor = exp(-0.5 * sqr(frequency / lowPassCutoffFrequency));
                    spec.z[p(1, ibin)] *= factor;
                    spec.z[p(2, ibin)] *= factor;
                }
                let him = Spectrum_to_Sound(&spec)?;
                let nx = thee.nx; asigna(thee.z.row_mut(ichan as usize), part(him.z.row(1), 1, nx));
            }
        }
        Ok(Sound_to_Pitch_any(&thee, veryAccurate as i64, 3.0, timeStep, pitchFloor, pitchTop, maxnCandidates, silenceThreshold, voicingThreshold, octaveCost, octaveJumpCost, voicedUnvoicedCost)?)
    })().context(|| format!("{}: pitch analysis (filtered AC) not performed.", messageName(me)))
}
pub fn Sound_to_Pitch_filteredCc(me: &Sound, timeStep: f64, pitchFloor: f64, pitchTop: f64, maxnCandidates: i64, veryAccurate: bool, attenuationAtTop: f64, silenceThreshold: f64, voicingThreshold: f64, octaveCost: f64, octaveJumpCost: f64, voicedUnvoicedCost: f64) -> R<Pitch> {
    (|| -> R<Pitch> {
        let lowPassCutoffFrequency = pitchTop / NUMsqrt_e(-2.0 * log(attenuationAtTop))?;
        let mut thee = copia(me);
        if me.ny == 1 {
            let mut spec = Sound_to_Spectrum(me, true)?;
            for ibin in 1..=spec.nx {
                let mut frequency = Sampled_indexToX(&spec, ibin);
                let mut factor = exp(-0.5 * sqr(frequency / lowPassCutoffFrequency));
                spec.z[p(1, ibin)] *= factor;
                spec.z[p(2, ibin)] *= factor;
            }
            let mut him = Spectrum_to_Sound(&spec)?;
            let nx = thee.nx; asigna(thee.z.row_mut(1 as usize), part(him.z.row(1), 1, nx));
        } else {
            for ichan in 1..=me.ny {
                let channel = Sound_extractChannel(me, ichan)?;
                let mut spec = Sound_to_Spectrum(&channel, true)?;
                for ibin in 1..=spec.nx {
                    let frequency = Sampled_indexToX(&spec, ibin);
                    let factor = exp(-0.5 * sqr(frequency / lowPassCutoffFrequency));
                    spec.z[p(1, ibin)] *= factor;
                    spec.z[p(2, ibin)] *= factor;
                }
                let him = Spectrum_to_Sound(&spec)?;
                let nx = thee.nx; asigna(thee.z.row_mut(ichan as usize), part(him.z.row(1), 1, nx));
            }
        }
        Ok(Sound_to_Pitch_any(&thee, 2 + veryAccurate as i64, 1.0, timeStep, pitchFloor, pitchTop, maxnCandidates, silenceThreshold, voicingThreshold, octaveCost, octaveJumpCost, voicedUnvoicedCost)?)
    })().context(|| format!("{}: pitch analysis (filtered CC) not performed.", messageName(me)))
}


/// Suma secuencial de Sound_into_PitchFrame. La precisi?n del hilo se
/// consulta en Largo con una suma que s?lo es exacta con 64 bits.
fn suma_productos(v: &[f64]) -> f64 {
    #[cfg(target_arch = "x86_64")]
    if !v.is_empty() && v.iter().all(|x| x.is_finite()) {
        let uno = Largo::from(1.0);
        let ext = (uno + Largo::from(f64::EPSILON * 0.5)) - uno;
        let control: u16 = if ext.f64() == 0.0 { 0x027f } else { 0x037f };
        let mut anterior = 0u16;
        let mut suma = 0f64;
        // Un fadd por elemento v?lido, sin reasociar. La pila x87 queda vac?a.
        unsafe {
            std::arch::asm!(
                "fnstcw word ptr [{old}]", "fldcw word ptr [{cw}]", "fldz",
                "2:", "fadd qword ptr [{x}]", "add {x}, 8", "dec {n}", "jnz 2b",
                "fstp qword ptr [{out}]", "fldcw word ptr [{old}]",
                old = in(reg) &mut anterior, cw = in(reg) &control,
                x = inout(reg) v.as_ptr() => _, n = inout(reg) v.len() => _,
                out = in(reg) &mut suma, out("st(0)") _, options(nostack)
            );
        }
        return suma;
    }
    v.iter().fold(Largo::from(0.0), |s, &x| s + Largo::from(x)).f64()
}
