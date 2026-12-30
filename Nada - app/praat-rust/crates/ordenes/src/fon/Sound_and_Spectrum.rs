// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_and_Spectrum.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función columnMeans_VEC_out
pub fn Sound_to_Spectrum(me: &Sound, fast: bool) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let numberOfFourierSamples = (if fast { Melder_iroundUpToPowerOfTwo(me.nx) } else { me.nx });
        let numberOfChannels = me.ny;
        let numberOfFrequencies = numberOfFourierSamples / 2 + 1;
        let mut data = vec![0.0; (numberOfFourierSamples) as usize];
        columnMeans_VEC_out(part_mut(&mut data, 1, me.nx), &me.z);
        llena(part_mut(&mut data, me.nx + 1, numberOfFourierSamples), 0.0);
        let fourierTable = NUMFourierTable_create(numberOfFourierSamples);
        NUMfft_forward(&fourierTable, &mut data);
        let mut thee = Spectrum_create(0.5 / me.dx, numberOfFrequencies)?;
        thee.dx = 1.0 / (me.dx * numberOfFourierSamples as f64);
        let thee_dx = thee.dx; let (re, im) = dos_filas(&mut thee.z, 1, 2);
        
        let scaling = me.dx;
        re[u(1)] = data[u(1)] * scaling;
        im[u(1)] = 0.0;
        for i in 2..numberOfFrequencies {
            re[u(i)] = data[u(i + i - 2)] * scaling;
            im[u(i)] = data[u(i + i - 1)] * scaling;
        }
        if (numberOfFourierSamples & 1) != 0 {
            if numberOfFourierSamples > 1 {
                re[u(numberOfFrequencies)] = data[u(numberOfFourierSamples - 1)] * scaling;
                im[u(numberOfFrequencies)] = data[u(numberOfFourierSamples)] * scaling;
            }
        } else {
            re[u(numberOfFrequencies)] = data[u(numberOfFourierSamples)] * scaling;
            im[u(numberOfFrequencies)] = 0.0;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Spectrum.", messageName(me)))
}
pub fn Spectrum_to_Sound(me: &Spectrum) -> R<Sound> {
    (|| -> R<Sound> {
        let re = me.z.row(1 as usize);
        let im = me.z.row(2 as usize);
        let lastFrequency = fma((me.nx - 1) as f64, me.dx, me.x1);
        let originalNumberOfSamplesProbablyOdd = (im[u(me.nx)] != 0.0 || me.xmax - lastFrequency > 0.25 * me.dx);
        if me.x1 != 0.0 {
            return throw(format!("A Fourier-transformable Spectrum must have a first frequency of 0 Hz, not {} Hz.", d(me.x1)));
        }
        let numberOfSamples = 2 * me.nx - (if originalNumberOfSamplesProbablyOdd { 1 } else { 2 });
        let mut thee = Sound_createSimple(1, 1.0 / me.dx, numberOfSamples as f64 * me.dx)?;
        let amp = thee.z.row_mut(1 as usize);
        let scaling = me.dx;
        amp[u(1)] = re[u(1)] * scaling;
        for i in 2..me.nx {
            amp[u(i + i - 1)] = re[u(i)] * scaling;
            amp[u(i + i)] = im[u(i)] * scaling;
        }
        if originalNumberOfSamplesProbablyOdd {
            amp[u(numberOfSamples)] = re[u(me.nx)] * scaling;
            if numberOfSamples > 1 {
                amp[u(2)] = im[u(me.nx)] * scaling;
            }
        } else {
            amp[u(2)] = re[u(me.nx)] * scaling;
        }
        NUMrealft(amp, -1);
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}
// REVISAR: función VECburg
pub fn Spectrum_lpcSmoothing(me: &Spectrum, numberOfPeaks: i64, preemphasisFrequency: f64) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let numberOfCoefficients = 2 * numberOfPeaks;
        let mut sound = Spectrum_to_Sound(me)?;
        let dx = sound.dx; VECpreemphasize_f_inplace(sound.z.row_mut(1 as usize), dx, preemphasisFrequency);
        let mut a = vec![0.0; (numberOfCoefficients) as usize];
        let gain = VECburg(&mut a, sound.z.row(1 as usize));
        for i in 1..=numberOfCoefficients {
            a[u(i)] = -a[u(i)];
        }
        let mut thee = copia(me);
        let nfft = 2 * (thee.nx - 1);
        let ndata = Melder_clippedRight(numberOfCoefficients, nfft - 1);
        let scale = 10.0 * (if gain > 0.0 { sqrt(gain) } else { 1.0 }) / numberOfCoefficients as f64;
        let mut data = vec![0.0; (nfft) as usize];
        data[u(1)] = 1.0;
        for i in 1..=ndata {
            data[u(i + 1)] = a[u(i)];
        }
        NUMrealft(&mut data, 1);
        let thee_dx = thee.dx; let (re, im) = dos_filas(&mut thee.z, 1, 2);
        
        re[u(1)] = scale / data[u(1)];
        im[u(1)] = 0.0;
        let halfnfft = nfft / 2;
        for i in 2..=halfnfft {
            let realPart = data[u(i + i - 1)];
            let imaginaryPart = data[u(i + i)];
            re[u(i)] = scale / hypot(realPart, imaginaryPart) / (1.0 + thee_dx * (i - 1) as f64 / preemphasisFrequency);
            im[u(i)] = 0.0;
        }
        re[u(halfnfft + 1)] = scale / data[u(2)] / (1.0 + thee_dx * halfnfft as f64 / preemphasisFrequency);
        im[u(halfnfft + 1)] = 0.0;
        Ok(thee)
    })().context(|| format!("{}: not smoothed.", messageName(me)))
}
pub fn Sound_filter_passHannBand(me: &Sound, fmin: f64, fmax: f64, smooth: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        if me.ny == 1 {
            let mut spec = Sound_to_Spectrum(me, true)?;
            Spectrum_passHannBand(&mut spec, fmin, fmax, smooth);
            let mut him = Spectrum_to_Sound(&spec)?;
            let nx = thee.nx; asigna(thee.z.row_mut(1), part(him.z.row(1), 1, nx));
        } else {
            for ichan in 1..=me.ny {
                let channel = Sound_extractChannel(me, ichan)?;
                let mut spec = Sound_to_Spectrum(&channel, true)?;
                Spectrum_passHannBand(&mut spec, fmin, fmax, smooth);
                let him = Spectrum_to_Sound(&spec)?;
                let nx = thee.nx; asigna(thee.z.row_mut(ichan as usize), part(him.z.row(1), 1, nx));
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not filtered (pass Hann band).", messageName(me)))
}
pub fn Sound_filter_stopHannBand(me: &Sound, fmin: f64, fmax: f64, smooth: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        if me.ny == 1 {
            let mut spec = Sound_to_Spectrum(me, true)?;
            Spectrum_stopHannBand(&mut spec, fmin, fmax, smooth);
            let mut him = Spectrum_to_Sound(&spec)?;
            let nx = thee.nx; asigna(thee.z.row_mut(1), part(him.z.row(1), 1, nx));
        } else {
            for ichan in 1..=me.ny {
                let channel = Sound_extractChannel(me, ichan)?;
                let mut spec = Sound_to_Spectrum(&channel, true)?;
                Spectrum_stopHannBand(&mut spec, fmin, fmax, smooth);
                let him = Spectrum_to_Sound(&spec)?;
                let nx = thee.nx; asigna(thee.z.row_mut(ichan as usize), part(him.z.row(1), 1, nx));
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not filtered (stop Hann band).", messageName(me)))
}

