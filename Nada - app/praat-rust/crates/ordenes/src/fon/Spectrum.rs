// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Spectrum.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Spectrum_create(fmax: f64, nf: i64) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let mut me = Spectrum::default();
        Matrix_init(&mut me, 0.0, fmax, nf, fmax / (nf - 1) as f64, 0.0, 1.0, 2.0, 2, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Spectrum not created.".into())
}
pub fn Spectrum_getPowerDensityRange(me: &Spectrum, minimum: &mut f64, maximum: &mut f64) -> i64 {
    *minimum = 1e308;
    *maximum = 0.0;
    for ifreq in 1..=me.nx {
        let oneSidedPowerSpectralDensity = 2.0 * (sqr(me.z[p(1, ifreq)]) + sqr(me.z[p(2, ifreq)])) * me.dx;
        if oneSidedPowerSpectralDensity < *minimum {
            *minimum = oneSidedPowerSpectralDensity;
        }
        if oneSidedPowerSpectralDensity > *maximum {
            *maximum = oneSidedPowerSpectralDensity;
        }
    }
    if *maximum == 0.0 {
        return 0;
    }
    *minimum = 10.0 * log10(*minimum / 4.0e-10);
    *maximum = 10.0 * log10(*maximum / 4.0e-10);
    1
}
pub fn Spectrum_tabulate(me: &Spectrum, includeBinNumbers: bool, includeFrequency: bool, includeRealPart: bool, includeImaginaryPart: bool, includeEnergyDensity: bool, includePowerDensity: bool) -> R<Table> {
    (|| -> R<Table> {
        let mut thee = Table_createWithoutColumnNames(me.nx, includeBinNumbers as i64 + includeFrequency as i64 + includeRealPart as i64 + includeImaginaryPart as i64 + includeEnergyDensity as i64 + includePowerDensity as i64)?;
        let mut icol = 0;
        if includeBinNumbers {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "bin")?;
        }
        if includeFrequency {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "freq(Hz)")?;
        }
        if includeRealPart {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "re(Pa/Hz)")?;
        }
        if includeImaginaryPart {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "im(Pa/Hz)")?;
        }
        if includeEnergyDensity {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "energy(Pa^2/Hz^2)")?;
        }
        if includePowerDensity {
            Table_renameColumn_e(&mut thee, { icol += 1; icol }, "pow(dB/Hz)")?;
        }
        for ibin in 1..=me.nx {
            icol = 0;
            if includeBinNumbers {
                Table_setNumericValue(&mut thee, ibin, { icol += 1; icol }, ibin as f64)?;
            }
            if includeFrequency {
                Table_setNumericValue(&mut thee, ibin, { icol += 1; icol }, fma((ibin - 1) as f64, me.dx, me.x1))?;
            }
            if includeRealPart {
                Table_setNumericValue(&mut thee, ibin, { icol += 1; icol }, me.z[p(1, ibin)])?;
            }
            if includeImaginaryPart {
                Table_setNumericValue(&mut thee, ibin, { icol += 1; icol }, me.z[p(2, ibin)])?;
            }
            if includeEnergyDensity {
                Table_setNumericValue(&mut thee, ibin, { icol += 1; icol }, Sampled_getValueAtSample(me, ibin, 0, 1))?;
            }
            if includePowerDensity {
                Table_setNumericValue(&mut thee, ibin, { icol += 1; icol }, Sampled_getValueAtSample(me, ibin, 0, 2))?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Table.", messageName(me)))
}
// REVISAR: función ARRAY_TO_STRVEC
pub fn Spectrum_tabulate_verbose(me: &Spectrum) -> R<Table> {
    (|| -> R<Table> {
        let columnNames = vec!["bin".to_string(), "frequency(Hz)".to_string(), "re(Pa/Hz)".to_string(), "im(Pa/Hz)".to_string(), "energySpectralDensity(Pa^2s/Hz)".to_string(), "startOfBinWithinDomain(Hz)".to_string(), "endOfBinWithinDomain(Hz)".to_string(), "binWidthWithinDomain(Hz)".to_string(), "binEnergy(Pa^2s)".to_string(), "powerSpectralDensity(Pa^2/Hz)".to_string(), "powerSpectralDensityInAir(W/m^2/Hz)".to_string(), "auditorySpectralDensityLevel(dB/Hz)".to_string(), "binPower(Pa^2)".to_string(), "binPowerInAir(W/m^2)".to_string()];
        let mut thee = Table_createWithColumnNames(me.nx, &columnNames)?;
        for ibin in 1..=me.nx {
            Table_setNumericValue(&mut thee, ibin, 1, ibin as f64)?;
            let frequency = fma((ibin - 1) as f64, me.dx, me.x1);
            Table_setNumericValue(&mut thee, ibin, 2, frequency)?;
            let re = me.z[p(1, ibin)];
            let im = me.z[p(2, ibin)];
            Table_setNumericValue(&mut thee, ibin, 3, re)?;
            Table_setNumericValue(&mut thee, ibin, 4, im)?;
            let energySpectralDensity = Sampled_getValueAtSample(me, ibin, 0, 1);
            Table_setNumericValue(&mut thee, ibin, 5, energySpectralDensity)?;
            let startOfBinWithinDomain = Melder_clipped(me.xmin, fma(-0.5, me.dx, frequency), me.xmax);
            Table_setNumericValue(&mut thee, ibin, 6, startOfBinWithinDomain)?;
            let endOfBinWithinDomain = Melder_clipped(me.xmin, fma(0.5, me.dx, frequency), me.xmax);
            Table_setNumericValue(&mut thee, ibin, 7, endOfBinWithinDomain)?;
            let binWidthWithinDomain = endOfBinWithinDomain - startOfBinWithinDomain;
            Table_setNumericValue(&mut thee, ibin, 8, binWidthWithinDomain)?;
            Table_setNumericValue(&mut thee, ibin, 9, energySpectralDensity * binWidthWithinDomain)?;
            let inverseOfEstimatedOriginalDuration = me.dx;
            let powerSpectralDensity = energySpectralDensity * inverseOfEstimatedOriginalDuration;
            Table_setNumericValue(&mut thee, ibin, 10, powerSpectralDensity)?;
            let RHO_C = 400.0;
            let powerSpectralDensityInAir = powerSpectralDensity / RHO_C;
            Table_setNumericValue(&mut thee, ibin, 11, powerSpectralDensityInAir)?;
            let auditorySpectralDensityLevel = Sampled_getValueAtSample(me, ibin, 0, 2);
            Table_setNumericValue(&mut thee, ibin, 12, auditorySpectralDensityLevel)?;
            Table_setNumericValue(&mut thee, ibin, 13, powerSpectralDensity * binWidthWithinDomain)?;
            Table_setNumericValue(&mut thee, ibin, 14, powerSpectralDensity * binWidthWithinDomain / RHO_C)?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Table.", messageName(me)))
}
pub fn Matrix_to_Spectrum(me: &Matrix) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        if me.ny != 2 {
            return throw("The Matrix should have exactly 2 rows.");
        }
        let mut thee = Spectrum::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Spectrum.", messageName(me)))
}
pub fn Spectrum_to_Matrix(me: &Spectrum) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
pub fn Spectrum_cepstralSmoothing(me: &Spectrum, bandWidth: f64) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let mut dBspectrum = copia(me);
        let nx = dBspectrum.nx;
        let (re, im) = dos_filas(&mut dBspectrum.z, 1, 2);
        for i in 1..=nx {
            re[u(i)] = log(sqr(re[u(i)]) + sqr(im[u(i)]) + 1e-308);
            im[u(i)] = 0.0;
        }
        let mut cepstrum = Spectrum_to_Sound(&dBspectrum)?;
        let factor = -bandWidth * bandWidth;
        for i in 1..=cepstrum.nx {
            let t = (i - 1) as f64 * cepstrum.dx;
            cepstrum.z[p(1, i)] *= exp(factor * sqr(t)) * (if i == 1 { 1.0 } else { 2.0 });
        }
        let mut thee = Sound_to_Spectrum(&cepstrum, true)?;
        let nx = thee.nx;
        let (re, im) = dos_filas(&mut thee.z, 1, 2);
        for i in 1..=nx {
            re[u(i)] = exp(0.5 * re[u(i)]);
            im[u(i)] = 0.0;
        }
        Ok(thee)
    })().context(|| format!("{}: cepstral smoothing not computed.", messageName(me)))
}
pub fn Spectrum_passHannBand(me: &mut Spectrum, fmin: f64, fmax0: f64, smooth: f64) {
    let fmax = (if fmax0 == 0.0 { me.xmax } else { fmax0 });
    let f1 = fmin - smooth;
    let f2 = fmin + smooth;
    let f3 = fmax - smooth;
    let f4 = fmax + smooth;
    let halfpibysmooth = (if smooth != 0.0 { NUMpi / (2.0 * smooth) } else { 0.0 });
    let (nx, dx, x1, xmax) = (me.nx, me.dx, me.x1, me.xmax);
    let (re, im) = dos_filas(&mut me.z, 1, 2);
    for i in 1..=nx {
        let frequency = fma((i - 1) as f64, dx, x1);
        if frequency < f1 || frequency > f4 {
            im[u(i)] = 0.0;
            re[u(i)] = im[u(i)];
        }
        if frequency < f2 && fmin > 0.0 {
            let mut factor = fma(-0.5, cos(halfpibysmooth * (frequency - f1)), 0.5);
            re[u(i)] *= factor;
            im[u(i)] *= factor;
        } else if frequency > f3 && fmax < xmax {
            let factor = fma(0.5, cos(halfpibysmooth * (frequency - f3)), 0.5);
            re[u(i)] *= factor;
            im[u(i)] *= factor;
        }
    }
}
pub fn Spectrum_stopHannBand(me: &mut Spectrum, fmin: f64, fmax0: f64, smooth: f64) {
    let fmax = (if fmax0 == 0.0 { me.xmax } else { fmax0 });
    let f1 = fmin - smooth;
    let f2 = fmin + smooth;
    let f3 = fmax - smooth;
    let f4 = fmax + smooth;
    let halfpibysmooth = (if smooth != 0.0 { NUMpi / (2.0 * smooth) } else { 0.0 });
    let (nx, dx, x1, xmax) = (me.nx, me.dx, me.x1, me.xmax);
    let (re, im) = dos_filas(&mut me.z, 1, 2);
    for i in 1..=nx {
        let frequency = fma((i - 1) as f64, dx, x1);
        if frequency < f1 || frequency > f4 {
            continue;
        }
        if frequency < f2 && fmin > 0.0 {
            let mut factor = fma(0.5, cos(halfpibysmooth * (frequency - f1)), 0.5);
            re[u(i)] *= factor;
            im[u(i)] *= factor;
        } else if frequency > f3 && fmax < xmax {
            let factor = fma(-0.5, cos(halfpibysmooth * (frequency - f3)), 0.5);
            re[u(i)] *= factor;
            im[u(i)] *= factor;
        } else {
            im[u(i)] = 0.0;
            re[u(i)] = im[u(i)];
        }
    }
}
pub fn Spectrum_getBandEnergy(me: &Spectrum, fmin: f64, fmax: f64) -> R<f64> {
    if me.xmin < 0.0 {
        return Ok(undefined);
    }
    Ok(Sampled_getIntegral(me, fmin, fmax, 0, 1, false)?)
}
pub fn Spectrum_getBandDensity(me: &Spectrum, fmin: f64, fmax: f64) -> R<f64> {
    if me.xmin < 0.0 {
        return Ok(undefined);
    }
    Ok(Sampled_getMean(me, fmin, fmax, 0, 1, false)?)
}
pub fn Spectrum_getBandDensityDifference(me: &Spectrum, lowBandMin: f64, lowBandMax: f64, highBandMin: f64, highBandMax: f64) -> R<f64> {
    let lowBandDensity = Spectrum_getBandDensity(me, lowBandMin, lowBandMax)?;
    let highBandDensity = Spectrum_getBandDensity(me, highBandMin, highBandMax)?;
    if isundef(lowBandDensity) || isundef(highBandDensity) {
        return Ok(undefined);
    }
    if lowBandDensity == 0.0 || highBandDensity == 0.0 {
        return Ok(undefined);
    }
    Ok(10.0 * log10(highBandDensity / lowBandDensity))
}
pub fn Spectrum_getBandEnergyDifference(me: &Spectrum, lowBandMin: f64, lowBandMax: f64, highBandMin: f64, highBandMax: f64) -> R<f64> {
    let lowBandEnergy = Spectrum_getBandEnergy(me, lowBandMin, lowBandMax)?;
    let highBandEnergy = Spectrum_getBandEnergy(me, highBandMin, highBandMax)?;
    if isundef(lowBandEnergy) || isundef(highBandEnergy) {
        return Ok(undefined);
    }
    if lowBandEnergy == 0.0 || highBandEnergy == 0.0 {
        return Ok(undefined);
    }
    Ok(10.0 * log10(highBandEnergy / lowBandEnergy))
}
pub fn Spectrum_getCentreOfGravity(me: &Spectrum, power: f64) -> f64 {
    let halfpower = 0.5 * power;
    let mut sumenergy = Largo::from(0.0);
    let mut sumfenergy = Largo::from(0.0);
    for i in 1..=me.nx {
        let re = me.z[p(1, i)];
        let im = me.z[p(2, i)];
        let mut energy = sqr(re) + sqr(im);
        let f = fma((i - 1) as f64, me.dx, me.x1);
        if halfpower != 1.0 {
            energy = pow(energy, halfpower);
        }
        sumenergy += Largo::from(energy);
        sumfenergy += Largo::from(f * energy);
    }
    if sumenergy == 0.0 { undefined } else { (sumfenergy / sumenergy).f64() }
}
pub fn Spectrum_getCentralMoment(me: &Spectrum, moment: f64, power: f64) -> f64 {
    let fmean = Spectrum_getCentreOfGravity(me, power);
    if isundef(fmean) {
        return undefined;
    }
    let halfpower = 0.5 * power;
    let mut sumenergy = Largo::from(0.0);
    let mut sumfenergy = Largo::from(0.0);
    for i in 1..=me.nx {
        let re = me.z[p(1, i)];
        let im = me.z[p(2, i)];
        let mut energy = sqr(re) + sqr(im);
        let f = fma((i - 1) as f64, me.dx, me.x1);
        if halfpower != 1.0 {
            energy = pow(energy, halfpower);
        }
        sumenergy += Largo::from(energy);
        sumfenergy += Largo::from(pow(f - fmean, moment) * energy);
    }
    (sumfenergy / sumenergy).f64()
}
pub fn Spectrum_getStandardDeviation(me: &Spectrum, power: f64) -> f64 {
    sqrt(Spectrum_getCentralMoment(me, 2.0, power))
}
pub fn Spectrum_getSkewness(me: &Spectrum, power: f64) -> f64 {
    let m2 = Spectrum_getCentralMoment(me, 2.0, power);
    let m3 = Spectrum_getCentralMoment(me, 3.0, power);
    if isundef(m2) || isundef(m3) || m2 == 0.0 {
        return undefined;
    }
    m3 / (m2 * sqrt(m2))
}
pub fn Spectrum_getKurtosis(me: &Spectrum, power: f64) -> f64 {
    let m2 = Spectrum_getCentralMoment(me, 2.0, power);
    let m4 = Spectrum_getCentralMoment(me, 4.0, power);
    if isundef(m2) || isundef(m4) || m2 == 0.0 {
        return undefined;
    }
    m4 / (m2 * m2) - 3.0
}
// REVISAR: campo o:MelderPoint.x; campo o:MelderPoint.y
pub fn Spectrum_getNearestMaximum(me: &Spectrum, frequency: f64) -> R<MelderPoint> {
    (|| -> R<MelderPoint> {
        let thee = Spectrum_to_SpectrumTier_peaks(me)?;
        let index = AnyTier_timeToNearestIndex(&thee, frequency);
        if index == 0 {
            return throw("No peak.");
        }
        let point = &thee.points.at[u(index)];
        let mut result: MelderPoint = Default::default();
        result.x = point.number;
        result.y = point.value;
        Ok(result)
    })().context(|| format!("{}: no nearest maximum found.", messageName(me)))
}

