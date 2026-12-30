// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_and_Spectrogram.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Sound_to_Spectrogram_e(me: &Sound, effectiveAnalysisWidth: f64, mut fmax: f64, minimumTimeStep1: f64, minimumFreqStep1: f64, windowType: kSound_to_Spectrogram_windowShape, maximumTimeOversampling: f64, maximumFreqOversampling: f64) -> R<Spectrogram> {
    (|| -> R<Spectrogram> {
        let nyquist = 0.5 / me.dx;
        let physicalAnalysisWidth = (if windowType == kSound_to_Spectrogram_windowShape::GAUSSIAN { 2.0 * effectiveAnalysisWidth } else { effectiveAnalysisWidth });
        let effectiveTimeWidth = effectiveAnalysisWidth / sqrt(NUMpi);
        let effectiveFreqWidth = 1.0 / effectiveTimeWidth;
        let minimumTimeStep2 = effectiveTimeWidth / maximumTimeOversampling;
        let minimumFreqStep2 = effectiveFreqWidth / maximumFreqOversampling;
        let timeStep = max(minimumTimeStep1, minimumTimeStep2);
        let mut freqStep = max(minimumFreqStep1, minimumFreqStep2);
        let physicalDuration = me.dx * me.nx as f64;
        let approximateNumberOfSamplesPerWindow = Melder_ifloor(physicalAnalysisWidth / me.dx)?;
        let halfnsamp_window = approximateNumberOfSamplesPerWindow / 2 - 1;
        let nsamp_window = halfnsamp_window * 2;
        if nsamp_window < 1 {
            return throw("Your analysis window is too short: less than two samples.");
        }
        if physicalAnalysisWidth > physicalDuration {
            return throw(format!("Your sound is too short:\nit should be at least as long as {}", if windowType == kSound_to_Spectrogram_windowShape::GAUSSIAN { "two window lengths." } else { "one window length." }));
        }
        let numberOfTimes = 1 + Melder_ifloor((physicalDuration - physicalAnalysisWidth) / timeStep)?;
        let t1 = fma(0.5, fma((me.nx - 1) as f64, me.dx, -((numberOfTimes - 1) as f64 * timeStep)), me.x1);
        if fmax <= 0.0 || fmax > nyquist {
            fmax = nyquist;
        }
        let mut numberOfFreqs = Melder_ifloor(fmax / freqStep)?;
        if numberOfFreqs < 1 {
            return throw("No frequency bins in spectrogram analysis. Raise the maximum frequency, or raise the window length. (Or lower the frequency step, if you have that.)");
        }
        let mut nsampFFT = 1;
        while nsampFFT < nsamp_window || (nsampFFT as f64) < (2 * numberOfFreqs) as f64 * (nyquist / fmax) {
            nsampFFT *= 2;
        }
        let half_nsampFFT = nsampFFT / 2;
        let binWidth_samples = max(1, Melder_ifloor(freqStep * me.dx * nsampFFT as f64)?);
        let binWidth_hertz = 1.0 / (me.dx * nsampFFT as f64);
        freqStep = binWidth_samples as f64 * binWidth_hertz;
        numberOfFreqs = Melder_ifloor(fmax / freqStep)?;
        if numberOfFreqs < 1 {
            return throw("No frequency bins in spectrogram analysis. Raise the maximum frequency, or raise the window length. (Or lower the frequency step, if you have that.)");
        }
        let mut thee = Spectrogram_create(me.xmin, me.xmax, numberOfTimes, timeStep, t1, 0.0, fmax, numberOfFreqs, freqStep, 0.5 * (freqStep - binWidth_hertz))?;
        let mut window = vec![0.0; (nsamp_window) as usize];
        let mut windowssq = Largo::from(0.0);
        for i in 1..=nsamp_window {
            let nSamplesPerWindow_f = physicalAnalysisWidth / me.dx;
            match windowType {
                kSound_to_Spectrogram_windowShape::SQUARE => {
                    {
                        window[u(i)] = 1.0;
                    }
                }
                kSound_to_Spectrogram_windowShape::HAMMING => {
                    {
                        let mut phase = i as f64 / nSamplesPerWindow_f;
                        window[u(i)] = fma(-0.46, cos(2.0 * NUMpi * phase), 0.54);
                    }
                }
                kSound_to_Spectrogram_windowShape::BARTLETT => {
                    {
                        let mut phase = i as f64 / nSamplesPerWindow_f;
                        window[u(i)] = 1.0 - fabs(fma(2.0, phase, -1.0));
                    }
                }
                kSound_to_Spectrogram_windowShape::WELCH => {
                    {
                        let mut phase = i as f64 / nSamplesPerWindow_f;
                        window[u(i)] = fma(-fma(2.0, phase, -1.0), fma(2.0, phase, -1.0), 1.0);
                    }
                }
                kSound_to_Spectrogram_windowShape::HANNING => {
                    {
                        let mut phase = i as f64 / nSamplesPerWindow_f;
                        window[u(i)] = 0.5 * (1.0 - cos(2.0 * NUMpi * phase));
                    }
                }
                kSound_to_Spectrogram_windowShape::GAUSSIAN => {
                    {
                        let imid = 0.5 * (nsamp_window + 1) as f64;
                        let edge = exp(-12.0);
                        let phase = (i as f64 - imid) / nSamplesPerWindow_f;
                        window[u(i)] = (exp(-48.0 * phase * phase) - edge) / (1.0 - edge);
                    }
                }
                _ => {
                    window[u(i)] = 1.0;
                }
            }
            windowssq += Largo::from(window[u(i)] * window[u(i)]);
        }
        let oneByBinWidth = 1.0 / windowssq.f64() / binWidth_samples as f64;
        let _progreso = praat_melder::progreso::Progreso::nuevo("Sound to Spectrogram...")?;
        {
            let (x1, dx) = (thee.x1, thee.dx);
            // El reparto usa solo índices. Cada hilo calcula una columna fuera
            // del cerrojo y la copia a la matriz final, almacenada por filas.
            let mut cuadros = vec![(); numberOfTimes as usize];
            let salida = std::sync::Mutex::new(&mut thee.z);
            praat_algoritmos::comun::por_cuadros(&mut cuadros, 15, || {
                Ok((
                    vec![0.0; nsampFFT as usize],
                    vec![0.0; (half_nsampFFT + 1) as usize],
                    NUMFourierTable_create(nsampFFT),
                    vec![0.0; numberOfFreqs as usize],
                ))
            }, |(data, spectrum, fftTable, bandas), iframe, _| {
                let t = fma((iframe - 1) as f64, dx, x1);
                let leftSample = Sampled_xToLowIndex(me, t)?;
                let rightSample = leftSample + 1;
                let startSample = rightSample - halfnsamp_window;
                let endSample = leftSample + halfnsamp_window;
                llena(spectrum, 0.0);
                for channel in 1..=me.ny {
                    let mut j = 1;
                    let mut i = startSample;
                    while j <= nsamp_window {
                        data[u(j)] = me.z[p(channel, { i += 1; i - 1 })] * window[u(j)];
                        j += 1;
                    }
                    for j in nsamp_window + 1..=nsampFFT {
                        data[u(j)] = 0.0;
                    }
                    praat_melder::progreso::analizados("Sound to Spectrogram", numberOfTimes, 0.0, 1.0)?;
                    NUMfft_forward(fftTable, data);
                    spectrum[u(1)] = fma(data[u(1)], data[u(1)], spectrum[u(1)]);
                    for i in 2..=half_nsampFFT {
                        spectrum[u(i)] += fma(data[u(i + i - 2)], data[u(i + i - 2)], data[u(i + i - 1)] * data[u(i + i - 1)]);
                    }
                    spectrum[u(half_nsampFFT + 1)] = fma(data[u(nsampFFT)], data[u(nsampFFT)], spectrum[u(half_nsampFFT + 1)]);
                }
                if me.ny > 1 {
                    for v_ in spectrum.iter_mut() { *v_ /= me.ny as f64; }
                }
                for iband in 1..=numberOfFreqs {
                    let lowerSample = (iband - 1) * binWidth_samples + 1;
                    let higherSample = lowerSample + binWidth_samples;
                    let power = NUMsum(part(spectrum, lowerSample, higherSample - 1));
                    bandas[u(iband)] = power * oneByBinWidth;
                }
                let mut z = salida.lock().unwrap();
                for (iband, &power) in bandas.iter().enumerate() {
                    z[(iband + 1, iframe as usize)] = power;
                }
                Ok(())
            })?;
        }
        Ok(thee)
    })().context(|| format!("{}: spectrogram analysis not performed.", messageName(me)))
}
pub fn Spectrogram_to_Sound(me: &Spectrogram, fsamp: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let dt = 1.0 / fsamp;
        let n = Melder_ifloor((me.xmax - me.xmin) / dt)?;
        if n < 0 {
            return nulo();
        }
        let mut you = Sound_create(1, me.xmin, me.xmax, n, dt, 0.5 * dt)?;
        for i in 1..=n {
            let t = Sampled_indexToX(&you, i);
            let rframe = Sampled_xToIndex(me, t);
            if rframe < 1.0 || rframe >= me.nx as f64 {
                continue;
            }
            let leftFrame = Melder_ifloor(rframe)?;
            let rightFrame = leftFrame + 1;
            let phase = rframe - leftFrame as f64;
            let mut value = Largo::from(0.0);
            for j in 1..=me.ny {
                let f = Matrix_rowToY(me, j);
                let power = fma(me.z[p(j, leftFrame)], (1.0 - phase), me.z[p(j, rightFrame)] * phase);
                value += Largo::from(sqrt(power) * sin(2.0 * NUMpi * f * t));
            }
            you.z[p(1, i)] = value.f64();
        }
        Ok(you)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}

