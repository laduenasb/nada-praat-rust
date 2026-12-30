// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_to_Intensity.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Sound_to_Intensity_(me: &Sound, pitchFloor: f64, mut timeStep: f64, subtractMeanPressure: bool) -> R<Intensity> {
    (|| -> R<Intensity> {
        if !(isdefined(pitchFloor)) { return throw("The pitch floor is undefined."); }
        if !(isdefined(timeStep)) { return throw("The time step is undefined."); }
        if !(timeStep >= 0.0) { return throw(format!("The time step should be zero (= automatic) or positive, instead of {} seconds.", d(timeStep))); }
        if !(me.dx > 0.0) { return throw(format!("The Sound's time step should be positive, instead of {} seconds.", d(me.dx))); }
        if !(pitchFloor > 0.0) { return throw(format!("The pitch floor should be positive, instead of {} Hz.", d(pitchFloor))); }
        let minimumNumberOfPeriodsNeededForReliablePitchMeasurement = 3.2;
        let periodCeiling = 1.0 / pitchFloor;
        let logicalWindowDuration = minimumNumberOfPeriodsNeededForReliablePitchMeasurement * periodCeiling;
        if timeStep == 0.0 {
            let defaultOversampling = 4.0;
            timeStep = logicalWindowDuration / defaultOversampling;
        }
        let physicalWindowDuration = 2.0 * logicalWindowDuration;
        let halfWindowDuration = 0.5 * physicalWindowDuration;
        let halfWindowSamples = Melder_ifloor(halfWindowDuration / me.dx)?;
        let windowNumberOfSamples = 2 * halfWindowSamples + 1;
        let mut amplitude = vec![0.0; (windowNumberOfSamples) as usize];
        let mut window = vec![0.0; (windowNumberOfSamples) as usize];
        let windowCentreSampleNumber = halfWindowSamples + 1;
        for i in 1..=windowNumberOfSamples {
            let x = (i - windowCentreSampleNumber) as f64 * me.dx / halfWindowDuration;
            let root = sqrt(Melder_clippedLeft(0.0, 1.0 - sqr(x)));
            window[u(i)] = NUMbessel_i0_f(fma(2.0 * NUMpi, NUMpi, 0.5) * root);
        }
        let mut numberOfFrames = 0;
        let mut thyFirstTime = 0.0;
        if Sampled_shortTermAnalysis(me, physicalWindowDuration, timeStep, &mut numberOfFrames, &mut thyFirstTime).is_err() {
            let physicalSoundDuration = me.nx as f64 * me.dx;
            return throw(format!("The physical duration of the sound (the number of samples times the sampling period) in an intensity analysis should be at least 6.4 divided by the pitch floor ({} Hz), i.e. at least {} s, instead of {} s.", d(pitchFloor), d(physicalWindowDuration), d(physicalSoundDuration)));
        }
        let mut thee = Intensity_create(me.xmin, me.xmax, numberOfFrames, timeStep, thyFirstTime)?;
        for iframe in 1..=numberOfFrames {
            let midTime = Sampled_indexToX(&thee, iframe);
            let soundCentreSampleNumber = Sampled_xToNearestIndex(me, midTime)?;
            let mut leftSample = soundCentreSampleNumber - halfWindowSamples;
            let mut rightSample = soundCentreSampleNumber + halfWindowSamples;
            Melder_clipLeft(1, &mut leftSample);
            Melder_clipRight(&mut rightSample, me.nx);
            if !(rightSample >= leftSample) { return throw(format!("Unexpected edge case: right sample ({}) less than left sample ({}).", rightSample, leftSample)); }
            let windowFromSoundOffset = windowCentreSampleNumber - soundCentreSampleNumber;
            let amplitudePart = part_mut(&mut amplitude, windowFromSoundOffset + leftSample, windowFromSoundOffset + rightSample);
            let windowPart = part(&window, windowFromSoundOffset + leftSample, windowFromSoundOffset + rightSample);
            let mut sumxw = Largo::from(0.0);
            let mut sumw = Largo::from(0.0);
            for ichan in 1..=me.ny {
                asigna(amplitudePart, part(me.z.row(ichan as usize), leftSample, rightSample));
                if subtractMeanPressure {
                    centre_VEC_inout(amplitudePart);
                }
                for isamp in 1..=amplitudePart.len() as i64 {
                    sumxw += Largo::from(sqr(amplitudePart[u(isamp)]) * windowPart[u(isamp)]);
                    sumw += Largo::from(windowPart[u(isamp)]);
                }
            }
            let intensity_in_Pa2 = (sumxw / sumw).f64();
            let hearingThreshold_in_Pa = 2.0e-5;
            let hearingThreshold_in_Pa2 = sqr(hearingThreshold_in_Pa);
            let intensity_re_hearingThreshold = intensity_in_Pa2 / hearingThreshold_in_Pa2;
            let intensity_in_dB_re_hearingThreshold = (if intensity_re_hearingThreshold < 1.0e-30 { -300.0 } else { 10.0 * log10(intensity_re_hearingThreshold) });
            thee.z[p(1, iframe)] = intensity_in_dB_re_hearingThreshold;
        }
        Ok(thee)
    })().context(|| format!("{}: intensity analysis not performed.", messageName(me)))
}
pub fn Sound_to_Intensity(me: &Sound, pitchFloor: f64, timeStep: f64, subtractMeanPressure: bool) -> R<Intensity> {
    let veryAccurate = false;
    if veryAccurate {
        let up = Sound_upsample(me)?;
        return Ok(Sound_to_Intensity_(&up, pitchFloor, timeStep, subtractMeanPressure)?);
    } else {
        return Ok(Sound_to_Intensity_(me, pitchFloor, timeStep, subtractMeanPressure)?);
    }
}
pub fn Sound_to_IntensityTier(me: &Sound, pitchFloor: f64, timeStep: f64, subtractMean: bool) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let intensity = Sound_to_Intensity(me, pitchFloor, timeStep, subtractMean)?;
        Ok(Intensity_downto_IntensityTier(&intensity)?)
    })().context(|| format!("{}: no IntensityTier created.", messageName(me)))
}

