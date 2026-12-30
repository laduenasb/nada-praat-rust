// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_enhance.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Sound_lengthen_overlapAdd(me: &Sound, fmin: f64, fmax: f64, factor: f64) -> R<Sound> {
    (|| -> R<Sound> {
        if me.ny > 1 {
            return throw("Overlap-add works only on mono sounds.");
        }
        let mut sound = copia(me);
        Vector_subtractMean(&mut sound);
        let pitch = Sound_to_Pitch(&sound, 0.8 / fmin, fmin, fmax)?;
        let pulses = Sound_Pitch_to_PointProcess_cc(&mut sound, &pitch)?;
        let pitchTier = Pitch_to_PitchTier(&pitch)?;
        let mut duration = DurationTier_create(me.xmin, me.xmax)?;
        RealTier_addPoint(&mut duration, 0.5 * (me.xmin + me.xmax), factor)?;
        let thee = Sound_Point_Pitch_Duration_to_Sound(&sound, &pulses, &pitchTier, &duration, 1.5 / fmin)?;
        Ok(thee)
    })().context(|| format!("{}: not lengthened.", messageName(me)))
}
pub fn Sound_deepenBandModulation(me: &Sound, enhancement_dB: f64, flow: f64, fhigh: f64, slowModulation: f64, fastModulation: f64, bandSmoothing: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        let maximumFactor = pow(10.0, enhancement_dB / 20.0);
        let alpha = sqrt(log(2.0));
        let alphaslow = alpha / slowModulation;
        let alphafast = alpha / fastModulation;
        for channel in 1..=me.ny {
            let channelSound = Sound_extractChannel(me, channel)?;
            let orgspec = Sound_to_Spectrum(&channelSound, true)?;
            let mut spec = copia(&orgspec);
            Spectrum_stopHannBand(&mut spec, flow, fhigh, bandSmoothing);
            let filtered = Spectrum_to_Sound(&spec)?;
            let mut n = thee.nx;
            let mut amp = thee.z.row_mut(channel as usize);
            for i in 1..=n {
                amp[u(i)] = filtered.z[p(1, i)];
            }
            let _progreso = praat_melder::progreso::Progreso::nuevo("Sound: Deepen band modulation...")?;
            let mut fmin = flow;
            while fmin < fhigh {
                let fmid_bark = NUMhertzToBark(fmin) + 0.5;
                let fmax = Melder_clippedRight(NUMbarkToHertz(NUMhertzToBark(fmin) + 1.0), fhigh);
                praat_melder::progreso::avisa(fmin / fhigh, &format!("Band: {} ... {} Hz",
                    praat_melder::ftoa::fixed(fmin, 0), praat_melder::ftoa::fixed(fmax, 0)))?;
                spec.z = orgspec.z.clone();
                Spectrum_passHannBand(&mut spec, fmin, fmax, bandSmoothing);
                let band = Spectrum_to_Sound(&spec)?;
                let mut intensity = copia(&band);
                n = intensity.nx;
                let amp = intensity.z.row_mut(1 as usize);
                for i in 1..=n {
                    amp[u(i)] = 10.0 * log10(fma(amp[u(i)], amp[u(i)], 1e-6));
                }
                let mut intensityFilter = Sound_to_Spectrum(&intensity, true)?;
                n = intensityFilter.nx;
                for i in 1..=n {
                    let frequency = fma((i - 1) as f64, intensityFilter.dx, intensityFilter.x1);
                    let slow = alphaslow * frequency;
                    let fast = alphafast * frequency;
                    let factor = exp(-fast * fast) - exp(-slow * slow);
                    intensityFilter.z[p(1, i)] *= factor;
                    intensityFilter.z[p(2, i)] *= factor;
                }
                intensity = Spectrum_to_Sound(&intensityFilter)?;
                n = intensity.nx;
                let amp = intensity.z.row_mut(1 as usize);
                for i in 1..=n {
                    amp[u(i)] = pow(10.0, amp[u(i)] / 2.0);
                }
                let ceiling = fma((maximumFactor - 1.0), fma(-0.5, cos(NUMpi * fmid_bark / 13.0), 0.5), 1.0);
                for i in 1..=n {
                    amp[u(i)] = 1.0 / (1.0 / amp[u(i)] + 1.0 / ceiling);
                }
                n = thee.nx;
                let amp = thee.z.row_mut(channel as usize);
                for i in 1..=n {
                    amp[u(i)] = fma(band.z[p(1, i)], intensity.z[p(1, i)], amp[u(i)]);
                }
                fmin = fmax;
            }
        }
        Vector_scale(&mut thee, 0.99)?;
        Ok(thee)
    })().context(|| format!("{}: band modulation not deepened.", messageName(me)))
}

