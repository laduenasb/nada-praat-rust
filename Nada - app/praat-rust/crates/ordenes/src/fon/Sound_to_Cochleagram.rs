// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_to_Cochleagram.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función Melder_iround_tieDown
pub fn Sound_to_Cochleagram(me: &Sound, dt: f64, df: f64, dt_window: f64, forwardMaskingTime: f64) -> R<Cochleagram> {
    (|| -> R<Cochleagram> {
        let duration = me.nx as f64 * me.dx;
        let nFrames = 1 + Melder_ifloor((duration - dt_window) / dt)?;
        let mut nsamp_window = Melder_ifloor(dt_window / me.dx)?;
        let halfnsamp_window = nsamp_window / 2 - 1;
        let nf = Melder_iround_tieDown(25.6 / df)?;
        let dampingFactor = if forwardMaskingTime > 0.0 { exp(-dt / forwardMaskingTime) } else { 0.0 };
        let integrationCorrection = 1.0 - dampingFactor;
        nsamp_window = halfnsamp_window * 2;
        if nFrames < 2 {
            return nulo();
        }
        let t1 = fma(0.5, fma(-((nFrames - 1) as f64), dt, duration - me.dx), me.x1);
        let mut thee = Cochleagram_create(me.xmin, me.xmax, nFrames, dt, t1, df, nf)?;
        let mut window = Sound_createSimple(1, nsamp_window as f64 * me.dx, 1.0 / me.dx)?;
        for iframe in 1..=nFrames {
            let t = Sampled_indexToX(&thee, iframe);
            let leftSample = Sampled_xToLowIndex(me, t)?;
            let rightSample = leftSample + 1;
            let mut startSample = rightSample - halfnsamp_window;
            let mut endSample = rightSample + halfnsamp_window;
            if startSample < 1 {
                Melder_casual(&format!("Start sample too small: {startSample} instead of 1."));
                startSample = 1;
            }
            if endSample > me.nx {
                Melder_casual(&format!("End sample too small: {endSample} instead of {}.", me.nx));
                endSample = me.nx;
            }
            for i in 1..=nsamp_window {
                window.z[p(1, i)] = (if me.ny == 1 { me.z[p(1, i + startSample - 1)] } else { 0.5 * (me.z[p(1, i + startSample - 1)] + me.z[p(2, i + startSample - 1)]) }) * fma(-0.5, cos(2.0 * NUMpi * i as f64 / (nsamp_window + 1) as f64), 0.5);
            }
            let spec = Sound_to_Spectrum(&window, true)?;
            let excitation = Spectrum_to_Excitation(&spec, df)?;
            for ifreq in 1..=nf {
                thee.z[p(ifreq, iframe)] = excitation.z[p(1, ifreq)] + (if iframe > 1 { dampingFactor * thee.z[p(ifreq, iframe - 1)] } else { 0.0 });
            }
        }
        for iframe in 1..=nFrames {
            for ifreq in 1..=nf {
                thee.z[p(ifreq, iframe)] *= integrationCorrection;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Cochleagram.", messageName(me)))
}
pub fn createGammatone(midFrequency_Hertz: f64, samplingFrequency: f64) -> R<Sound> {
    let lengthOfGammatone_seconds = 50.0 / midFrequency_Hertz;
    let mut lengthOfGammatone_samples = 0;
    let latency = fma(1.95e-3, pow(midFrequency_Hertz / 1000.0, -0.725), 0.6e-3);
    let decayTime = 1e-3 * pow(midFrequency_Hertz / 1000.0, -0.663);
    let midFrequency_radPerSecond = 2.0 * NUMpi * midFrequency_Hertz;
    let mut gammatone = Sound_createSimple(1, lengthOfGammatone_seconds, samplingFrequency)?;
    lengthOfGammatone_samples = gammatone.nx;
    for itime in 1..=lengthOfGammatone_samples {
        let time_seconds = (itime as f64 - 0.5) / samplingFrequency;
        let timeAfterLatency = time_seconds - latency;
        let x = timeAfterLatency / decayTime;
        if time_seconds > latency {
            gammatone.z[p(1, itime)] = x * x * x * exp(-x) * cos(midFrequency_radPerSecond * timeAfterLatency);
        }
    }
    Ok(gammatone)
}
// REVISAR: índice en f64
pub fn Sound_to_Cochleagram_edb(me: &Sound, mut dtime: f64, dfreq: f64, hasSynapse: i64, replenishmentRate: f64, lossRate: f64, returnRate: f64, reprocessingRate: f64) -> R<Cochleagram> {
    (|| -> R<Cochleagram> {
        let duration_seconds = me.xmax;
        if dtime < me.dx {
            dtime = me.dx;
        }
        let ntime = Melder_iround(duration_seconds / dtime)?;
        if ntime < 2 {
            return nulo();
        }
        let nfreq = Melder_iround(25.6 / dfreq)?;
        let mut thee = Cochleagram_create(me.xmin, me.xmax, ntime, dtime, 0.5 * dtime, dfreq, nfreq)?;
        for ifreq in 1..=nfreq {
            let mut response = thee.z.row_mut(ifreq as usize);
            let midFrequency_Bark = (ifreq as f64 - 0.5) * dfreq;
            let midFrequency_Hertz = NUMbarkToHertz(midFrequency_Bark);
            let gammatone = createGammatone(midFrequency_Hertz, 1.0 / me.dx)?;
            let mut basil = Sounds_convolve(me, &gammatone, kSounds_convolve_scaling::SUM, kSounds_convolve_signalOutsideTimeDomain::ZERO)?;
            if hasSynapse != 0 {
                let dt = me.dx;
                let M = 1.0;
                let A = 5.0;
                let B = 300.0;
                let g = 2000.0;
                let mut y = replenishmentRate;
                let l = lossRate;
                let r = returnRate;
                let x = reprocessingRate;
                let h = 50000.0;
                let gdt = 1.0 - exp(-g * dt);
                let ydt = 1.0 - exp(-y * dt);
                let ldt = (1.0 - exp(-(l + r) * dt)) * l / (l + r);
                let rdt = (1.0 - exp(-(l + r) * dt)) * r / (l + r);
                let xdt = 1.0 - exp(-x * dt);
                let mut kt = g * A / (A + B);
                let mut c = M * y * kt / fma(l, kt, y * (l + r));
                let mut q = c * (l + r) / kt;
                let mut w = c * r / x;
                for itime in 1..=basil.nx {
                    let splusA = fma(basil.z[p(1, itime)], 10.0, A);
                    let replenish = (if M > q { ydt * (M - q) } else { 0.0 });
                    kt = (if splusA > 0.0 { gdt * splusA / (splusA + B) } else { 0.0 });
                    let eject = kt * q;
                    let loss = ldt * c;
                    let reuptake = rdt * c;
                    let reprocess = xdt * w;
                    q = q + replenish - eject + reprocess;
                    c = c + eject - loss - reuptake;
                    w = w + reuptake - reprocess;
                    basil.z[p(1, itime)] = h * c;
                }
            }
            if dtime == me.dx {
                for itime in 1..=ntime {
                    response[u(itime)] = basil.z[p(1, itime)];
                }
            } else {
                let d = dtime / basil.dx / 2.0;
                let factor = -6.0 / d / d;
                let area = d * sqrt(NUMpi / 6.0);
                let expmin6 = exp(-6.0);
                let onebyoneminexpmin6 = 1.0 / (1.0 - expmin6);
                for itime in 1..=ntime {
                    let t1 = (itime - 1) as f64 * dtime;
                    let t2 = t1 + dtime;
                    let mut mean = 0.0;
                    let mut i1 = 0;
                    let mut i2 = 0;
                    let n = Matrix_getWindowSamplesX(&basil, t1, t2, &mut i1, &mut i2)?;
                    if n <= 2 {
                        for isamp in i1..=i2 {
                            mean += basil.z[p(1, isamp)];
                        }
                        mean /= n as f64;
                    } else {
                        let muint = Melder_ifloor((i1 + i2) as f64 / 2.0)?;
                        let dint = Melder_ifloor(d)?;
                        for isamp in muint - dint..=muint + dint {
                            let mut y = 0.0;
                            if isamp < 1 || isamp > basil.nx { Melder_casual(&format!("isamp {isamp}")) } else {
                                y = basil.z[p(1, isamp)];
                            }
                            mean = fma(y * onebyoneminexpmin6, (exp(factor * (isamp - muint) as f64 * (isamp - muint) as f64) - expmin6), mean);
                        }
                        mean /= area;
                    }
                    response[u(itime)] = mean;
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Cochleagram (edb).", messageName(me)))
}

