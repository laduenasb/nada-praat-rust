// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Ltas.cpp (Paul Boersma), sin los dibujos.
use super::*;
use praat_melder::progreso::{self, Progreso};
pub fn Ltas_create(nx: i64, dx: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let mut me = Ltas::default();
        Matrix_init(&mut me, 0.0, nx as f64 * dx, nx, dx, 0.5 * dx, 1.0, 1.0, 1, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Ltas not created.".into())
}
pub fn Ltas_getSlope(me: &Ltas, f1min: f64, f1max: f64, f2min: f64, f2max: f64, averagingUnits: i64) -> R<f64> {
    let low = Sampled_getMean(me, f1min, f1max, 0, averagingUnits, false)?;
    let high = Sampled_getMean(me, f2min, f2max, 0, averagingUnits, false)?;
    if isundef(low) || isundef(high) {
        return Ok(undefined);
    }
    Ok(if averagingUnits == 3 { high - low } else { Function_convertSpecialToStandardUnit(me, high / low, 0, averagingUnits) })
}
pub fn Ltas_getLocalPeakHeight(me: &Ltas, environmentMin: f64, environmentMax: f64, peakMin: f64, peakMax: f64, averagingUnits: i64) -> R<f64> {
    let environmentLow = Sampled_getMean(me, environmentMin, peakMin, 0, averagingUnits, false)?;
    let environmentHigh = Sampled_getMean(me, peakMax, environmentMax, 0, averagingUnits, false)?;
    let peak = Sampled_getMean(me, peakMin, peakMax, 0, averagingUnits, false)?;
    if isundef(environmentLow) || isundef(environmentHigh) || isundef(peak) {
        return Ok(undefined);
    }
    Ok(if averagingUnits == 3 { fma(-0.5, (environmentLow + environmentHigh), peak) } else { Function_convertSpecialToStandardUnit(me, peak / (0.5 * (environmentLow + environmentHigh)), 0, averagingUnits) })
}
pub fn Ltas_to_Matrix(me: &Ltas) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
pub fn Matrix_to_Ltas(me: &Matrix) -> R<Ltas> {
    (|| -> R<Ltas> {
        let mut thee = Ltas::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Ltas.", messageName(me)))
}
pub fn Ltases_merge(ltases: &[&Ltas]) -> R<Ltas> {
    (|| -> R<Ltas> {
        if (ltases.len() as i64) < 1 {
            return throw("Cannot merge zero Ltas objects.");
        }
        let me = ltases[u(1)];
        let mut thee = copia(me);
        for iband in 1..=thee.nx {
            thee.z[p(1, iband)] = pow(10.0, thee.z[p(1, iband)] / 10.0);
        }
        for ispec in 2..=ltases.len() as i64 {
            let him = ltases[u(ispec)];
            if him.xmin != thee.xmin || him.xmax != thee.xmax {
                return throw("Frequency domains do not match.");
            }
            if him.dx != thee.dx {
                return throw("Bandwidths do not match.");
            }
            if him.nx != thee.nx || him.x1 != thee.x1 {
                return throw("Frequency bands do not match.");
            }
            for iband in 1..=thee.nx {
                thee.z[p(1, iband)] += pow(10.0, him.z[p(1, iband)] / 10.0);
            }
        }
        for iband in 1..=thee.nx {
            thee.z[p(1, iband)] = 10.0 * log10(thee.z[p(1, iband)]);
        }
        Ok(thee)
    })().context(|| "Ltas objects not merged.".into())
}
pub fn Ltases_average(ltases: &[&Ltas]) -> R<Ltas> {
    (|| -> R<Ltas> {
        let factor = -10.0 * log10((ltases.len() as i64) as f64);
        let mut thee = Ltases_merge(ltases)?;
        for iband in 1..=thee.nx {
            thee.z[p(1, iband)] += factor;
        }
        Ok(thee)
    })().context(|| "Ltas objects not averaged.".into())
}
pub fn Ltas_computeTrendLine(me: &Ltas, fmin: f64, fmax: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let mut imin = 0;
        let mut imax = 0;
        let mut n = 0;
        if { n = Sampled_getWindowSamples(me, fmin, fmax, &mut imin, &mut imax); n } < 2 {
            return throw(format!("Number of bins too low ({}). Should be at least 2.", n));
        }
        let mut thee = copia(me);
        let mut sum = Largo::from(0.0);
        let mut numerator = Largo::from(0.0);
        let mut denominator = Largo::from(0.0);
        for i in imin..=imax {
            sum += Largo::from(thee.z[p(1, i)]);
        }
        let amean = (sum / Largo::entero(n)).f64();
        let fmean = fma(fma(0.5, (imin + imax) as f64, -1.0), thee.dx, thee.x1);
        for i in imin..=imax {
            let da = thee.z[p(1, i)] - amean;
            let mut df = fma((i - 1) as f64, thee.dx, thee.x1) - fmean;
            numerator += Largo::from(da * df);
            denominator += Largo::from(df * df);
        }
        let slope = (numerator / denominator).f64();
        for i in 1..=thee.nx {
            let df = fma((i - 1) as f64, thee.dx, thee.x1) - fmean;
            thee.z[p(1, i)] = fma(slope, df, amean);
        }
        Ok(thee)
    })().context(|| format!("{}: trend line not computed.", messageName(me)))
}
pub fn Ltas_subtractTrendLine(me: &Ltas, fmin: f64, fmax: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let mut imin = 0;
        let mut imax = 0;
        let mut n = 0;
        if { n = Sampled_getWindowSamples(me, fmin, fmax, &mut imin, &mut imax); n } < 2 {
            return throw(format!("Number of bins too low ({}). Should be at least 2.", n));
        }
        let mut thee = copia(me);
        let mut sum = Largo::from(0.0);
        for i in imin..=imax {
            sum += Largo::from(thee.z[p(1, i)]);
        }
        let amean = sum.f64() / n as f64;
        let fmean = fma(fma(0.5, (imin + imax) as f64, -1.0), thee.dx, thee.x1);
        let mut numerator = Largo::from(0.0);
        let mut denominator = Largo::from(0.0);
        for i in imin..=imax {
            let da = thee.z[p(1, i)] - amean;
            let mut df = fma((i - 1) as f64, thee.dx, thee.x1) - fmean;
            numerator += Largo::from(da * df);
            denominator += Largo::from(df * df);
        }
        let slope = (numerator / denominator).f64();
        for i in 1..imin {
            thee.z[p(1, i)] = 0.0;
        }
        for i in imin..=imax {
            let df = fma((i - 1) as f64, thee.dx, thee.x1) - fmean;
            thee.z[p(1, i)] -= fma(slope, df, amean);
        }
        for i in imax + 1..=thee.nx {
            thee.z[p(1, i)] = 0.0;
        }
        Ok(thee)
    })().context(|| format!("{}: trend line not subtracted.", messageName(me)))
}
pub fn Spectrum_to_Ltas(me: &Spectrum, bandWidth: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let numberOfBands = Melder_iceiling((me.xmax - me.xmin) / bandWidth)?;
        if bandWidth <= me.dx {
            return throw(format!("Bandwidth must be greater than {}.", d(me.dx)));
        }
        let mut thee = Ltas::default();
        Matrix_init(&mut thee, me.xmin, me.xmax, numberOfBands, bandWidth, fma(0.5, bandWidth, me.xmin), 1.0, 1.0, 1, 1.0, 1.0)?;
        for iband in 1..=numberOfBands {
            let fmin = fma((iband - 1) as f64, bandWidth, thee.xmin);
            let meanEnergyDensity = Sampled_getMean(me, fmin, fmin + bandWidth, 0, 1, false)?;
            let meanPowerDensity = meanEnergyDensity * me.dx;
            thee.z[p(1, iband)] = if meanPowerDensity == 0.0 { -300.0 } else { 10.0 * log10(meanPowerDensity / 4.0e-10) };
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Ltas.", messageName(me)))
}
pub fn Spectrum_to_Ltas_1to1(me: &Spectrum) -> R<Ltas> {
    (|| -> R<Ltas> {
        let mut thee = Ltas::default();
        Matrix_init(&mut thee, me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 1.0, 1, 1.0, 1.0)?;
        for iband in 1..=me.nx {
            thee.z[p(1, iband)] = Sampled_getValueAtSample(me, iband, 0, 2);
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Ltas.", messageName(me)))
}
pub fn Sound_to_Ltas(me: &Sound, bandwidth: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let thee = Sound_to_Spectrum(me, true)?;
        let mut him = Spectrum_to_Ltas(&thee, bandwidth)?;
        let correction = -10.0 * log10(thee.dx * me.nx as f64 * me.dx);
        for iband in 1..=him.nx {
            him.z[p(1, iband)] += correction;
        }
        Ok(him)
    })().context(|| format!("{}: LTAS analysis not performed.", messageName(me)))
}
pub fn PointProcess_Sound_to_Ltas(pulses: &PointProcess, sound: &Sound, maximumFrequency: f64, bandWidth: f64, shortestPeriod: f64, longestPeriod: f64, maximumPeriodFactor: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let mut numberOfPeriods = pulses.nt - 2;
        let mut totalNumberOfEnergies = 0;
        let mut ltas = Ltas_create(Melder_ifloor(maximumFrequency / bandWidth)?, bandWidth)?;
        ltas.xmax = maximumFrequency;
        let mut numbers = copia(&ltas);
        if numberOfPeriods < 1 {
            return throw("Cannot compute an Ltas if there are no periods in the point process.");
        }
        let _progreso = Progreso::nuevo("PointProcess & Sound: To Ltas...")?;
        for ipulse in 2..pulses.nt {
            let leftInterval = pulses.t[u(ipulse)] - pulses.t[u(ipulse - 1)];
            let rightInterval = pulses.t[u(ipulse + 1)] - pulses.t[u(ipulse)];
            let intervalFactor = if leftInterval > rightInterval { leftInterval / rightInterval } else { rightInterval / leftInterval };
            progreso::avisa(
                ipulse as f64 / pulses.nt as f64,
                &format!("Sound & PointProcess: To Ltas: pulse {ipulse} out of {}", pulses.nt),
            )?;
            if leftInterval >= shortestPeriod && leftInterval <= longestPeriod && rightInterval >= shortestPeriod && rightInterval <= longestPeriod && intervalFactor <= maximumPeriodFactor {
                let period = Sound_extractPart(sound, fma(-0.5, leftInterval, pulses.t[u(ipulse)]), fma(0.5, rightInterval, pulses.t[u(ipulse)]), kSound_windowShape::RECTANGULAR, 1.0, false)?;
                let spectrum = Sound_to_Spectrum(&period, false)?;
                for ifreq in 1..=spectrum.nx {
                    let mut frequency = fma((ifreq - 1) as f64, spectrum.dx, spectrum.xmin);
                    let realPart = spectrum.z[p(1, ifreq)];
                    let imaginaryPart = spectrum.z[p(2, ifreq)];
                    let energy = fma(realPart, realPart, imaginaryPart * imaginaryPart) * 2.0 * spectrum.dx;
                    let mut iband = Melder_iceiling(frequency / bandWidth)?;
                    if iband >= 1 && iband <= ltas.nx {
                        ltas.z[p(1, iband)] += energy;
                        numbers.z[p(1, iband)] += 1.0;
                        totalNumberOfEnergies += 1;
                    }
                }
            } else {
                numberOfPeriods -= 1;
            }
        }
        if numberOfPeriods < 1 {
            return throw("There are no periods in the point process.");
        }
        for iband in 1..=ltas.nx {
            if numbers.z[p(1, iband)] == 0.0 {
                ltas.z[p(1, iband)] = undefined;
            } else {
                let totalEnergyInThisBand = ltas.z[p(1, iband)];
                if false {
                    let energyDensityInThisBand = totalEnergyInThisBand / ltas.dx;
                    let powerDensityInThisBand = energyDensityInThisBand / (sound.xmax - sound.xmin);
                    ltas.z[p(1, iband)] = 10.0 * log10(powerDensityInThisBand / 4.0e-10);
                } else {
                    let meanEnergyInThisBand = totalEnergyInThisBand / numbers.z[p(1, iband)];
                    let meanNumberOfEnergiesPerBand = totalNumberOfEnergies as f64 / ltas.nx as f64;
                    let redistributedEnergyInThisBand = meanEnergyInThisBand * meanNumberOfEnergiesPerBand;
                    let redistributedEnergyDensityInThisBand = redistributedEnergyInThisBand / ltas.dx;
                    let redistributedPowerDensityInThisBand = redistributedEnergyDensityInThisBand / (sound.xmax - sound.xmin);
                    ltas.z[p(1, iband)] = 10.0 * log10(redistributedPowerDensityInThisBand / 4.0e-10);
                }
            }
        }
        for iband in 1..=ltas.nx {
            if isundef(ltas.z[p(1, iband)]) {
                let mut ibandleft = iband - 1;
                let mut ibandright = iband + 1;
                while ibandleft >= 1 && isundef(ltas.z[p(1, ibandleft)]) {
                    ibandleft -= 1;
                }
                while ibandright <= ltas.nx && isundef(ltas.z[p(1, ibandright)]) {
                    ibandright += 1;
                }
                if ibandleft < 1 && ibandright > ltas.nx {
                    return throw("Cannot create an Ltas without energy in any bins.");
                }
                if ibandleft < 1 {
                    ltas.z[p(1, iband)] = ltas.z[p(1, ibandright)];
                } else if ibandright > ltas.nx {
                    ltas.z[p(1, iband)] = ltas.z[p(1, ibandleft)];
                } else {
                    let frequency = fma((iband - 1) as f64, ltas.dx, ltas.x1);
                    let fleft = fma((ibandleft - 1) as f64, ltas.dx, ltas.x1);
                    let fright = fma((ibandright - 1) as f64, ltas.dx, ltas.x1);
                    ltas.z[p(1, iband)] = fma((fright - frequency), ltas.z[p(1, ibandleft)], (frequency - fleft) * ltas.z[p(1, ibandright)]) / (fright - fleft);
                }
            }
        }
        Ok(ltas)
    })().context(|| format!("{} & {}: LTAS analysis not performed.", messageName(sound), messageName(pulses)))
}
pub fn Sound_to_Ltas_pitchCorrected(sound: &mut Sound, pitchFloor: f64, pitchCeiling: f64, maximumFrequency: f64, bandWidth: f64, shortestPeriod: f64, longestPeriod: f64, maximumPeriodFactor: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let pulses = Sound_to_PointProcess_periodic_cc(sound, pitchFloor, pitchCeiling)?;
        let ltas = PointProcess_Sound_to_Ltas(&pulses, sound, maximumFrequency, bandWidth, shortestPeriod, longestPeriod, maximumPeriodFactor)?;
        Ok(ltas)
    })().context(|| format!("{}: pitch-corrected LTAS analysis not performed.", messageName(sound)))
}
pub fn PointProcess_Sound_to_Ltas_harmonics(pulses: &PointProcess, sound: &Sound, maximumHarmonic: i64, shortestPeriod: f64, longestPeriod: f64, maximumPeriodFactor: f64) -> R<Ltas> {
    (|| -> R<Ltas> {
        let mut numberOfPeriods = pulses.nt - 2;
        let mut ltas = Ltas_create(maximumHarmonic, 1.0)?;
        ltas.xmax = maximumHarmonic as f64;
        if numberOfPeriods < 1 {
            return throw("There are no periods in the point process.");
        }
        let _progreso = Progreso::nuevo("PointProcess & Sound: To LTAS (harmonics)...")?;
        for ipulse in 2..pulses.nt {
            let leftInterval = pulses.t[u(ipulse)] - pulses.t[u(ipulse - 1)];
            let rightInterval = pulses.t[u(ipulse + 1)] - pulses.t[u(ipulse)];
            let intervalFactor = if leftInterval > rightInterval { leftInterval / rightInterval } else { rightInterval / leftInterval };
            progreso::avisa(
                ipulse as f64 / pulses.nt as f64,
                &format!("Sound & PointProcess: To Ltas: pulse {ipulse} out of {}", pulses.nt),
            )?;
            if leftInterval >= shortestPeriod && leftInterval <= longestPeriod && rightInterval >= shortestPeriod && rightInterval <= longestPeriod && intervalFactor <= maximumPeriodFactor {
                let mut localMaximumHarmonic = 0;
                let period = Sound_extractPart(sound, fma(-0.5, leftInterval, pulses.t[u(ipulse)]), fma(0.5, rightInterval, pulses.t[u(ipulse)]), kSound_windowShape::RECTANGULAR, 1.0, false)?;
                let spectrum = Sound_to_Spectrum(&period, false)?;
                localMaximumHarmonic = if maximumHarmonic < spectrum.nx { maximumHarmonic } else { spectrum.nx };
                for iharm in 1..=localMaximumHarmonic {
                    let realPart = spectrum.z[p(1, iharm)];
                    let imaginaryPart = spectrum.z[p(2, iharm)];
                    let energy = fma(realPart, realPart, imaginaryPart * imaginaryPart) * 2.0 * spectrum.dx;
                    ltas.z[p(1, iharm)] += energy;
                }
            } else {
                numberOfPeriods -= 1;
            }
        }
        if numberOfPeriods < 1 {
            return throw("There are no periods in the point process.");
        }
        for iharm in 1..=ltas.nx {
            if ltas.z[p(1, iharm)] == 0.0 {
                ltas.z[p(1, iharm)] = -300.0;
            } else {
                let energyInThisBand = ltas.z[p(1, iharm)];
                let powerInThisBand = energyInThisBand / (sound.xmax - sound.xmin);
                ltas.z[p(1, iharm)] = 10.0 * log10(powerInThisBand / 4.0e-10);
            }
        }
        Ok(ltas)
    })().context(|| format!("{} & {}: LTAS analysis (harmonics) not performed.", messageName(sound), messageName(pulses)))
}

