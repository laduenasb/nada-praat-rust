// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Sound_create(numberOfChannels: i64, xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut me = Sound::default();
        Matrix_init(&mut me, xmin, xmax, nx, dx, x1, 1.0, numberOfChannels as f64, numberOfChannels, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Sound not created.".into())
}
// REVISAR: función round; nombre INT32_MAX
pub fn Sound_createSimple(numberOfChannels: i64, duration: f64, samplingFrequency: f64) -> R<Sound> {
    let numberOfSamples_real = round(duration * samplingFrequency);
    if numberOfSamples_real > INT32_MAX as f64 {
        return throw(format!("Cannot create sounds with more than {} samples, because they cannot be saved to disk.", ftoa::big_integer(INT32_MAX)));
    }
    Ok(Sound_create(numberOfChannels, 0.0, duration, numberOfSamples_real as i64, 1.0 / samplingFrequency, 0.5 / samplingFrequency)?)
}
pub fn Sound_convertToMono(me: &Sound) -> R<Sound> {
    if me.ny == 1 {
        return Ok(copia(me));
    }
    (|| -> R<Sound> {
        let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        if me.ny == 2 {
            for i in 1..=me.nx {
                thee.z[p(1, i)] = 0.5 * (me.z[p(1, i)] + me.z[p(2, i)]);
            }
        } else {
            for i in 1..=me.nx {
                let mut sum = Largo::from(me.z[p(1, i)] + me.z[p(2, i)] + me.z[p(3, i)]);
                for channel in 4..=me.ny {
                    sum += Largo::from(me.z[p(channel, i)]);
                }
                thee.z[p(1, i)] = sum.f64() / me.ny as f64;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to mono.", messageName(me)))
}
pub fn Sound_convertToStereo(me: &Sound) -> R<Sound> {
    if me.ny == 2 {
        return Ok(copia(me));
    }
    (|| -> R<Sound> {
        if me.ny > 2 {
            return throw(format!("The Sound has {} channels; don't know which to choose.", me.ny));
        }
        let mut thee = Sound_create(2, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        for i in 1..=me.nx {
            thee.z[p(2, i)] = me.z[p(1, i)];
            thee.z[p(1, i)] = thee.z[p(2, i)];
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to stereo.", messageName(me)))
}
// REVISAR: campo .xmax; campo .xmin; campo o:OrderedOf.at; campo o:OrderedOf.size
pub fn Sounds_combineToStereo(me: &[&Sound]) -> R<Sound> {
    (|| -> R<Sound> {
        let mut totalNumberOfChannels = 0;
        let mut sharedSamplingPeriod = 0.0;
        for isound in 1..=me.len() as i64 {
            let sound = me[u(isound)];
            totalNumberOfChannels += sound.ny;
            if sharedSamplingPeriod == 0.0 {
                sharedSamplingPeriod = sound.dx;
            } else if sound.dx != sharedSamplingPeriod {
                return throw("To combine sounds, their sampling frequencies should be equal.\nYou could resample one or more of the sounds before combining.");
            }
        }
        let mut sharedMinimumTime = me[u(1)].xmin;
        let mut sharedMaximumTime = me[u(1)].xmax;
        for isound in 2..=me.len() as i64 {
            let sound = me[u(isound)];
            if sound.xmin < sharedMinimumTime {
                sharedMinimumTime = sound.xmin;
            }
            if sound.xmax > sharedMaximumTime {
                sharedMaximumTime = sound.xmax;
            }
        }
        let mut numberOfInitialZeroes = vec![0; me.len() as usize];
        let mut sharedNumberOfSamples = 0;
        let mut sumOfFirstTimes = 0.0;
        for isound in 1..=me.len() as i64 {
            let sound = me[u(isound)];
            numberOfInitialZeroes[u(isound)] = Melder_ifloor((sound.xmin - sharedMinimumTime) / sharedSamplingPeriod)?;
            let newFirstTime = fma(-sound.dx, numberOfInitialZeroes[u(isound)] as f64, sound.x1);
            sumOfFirstTimes += newFirstTime;
            let newNumberOfSamplesThroughLastNonzero = sound.nx + numberOfInitialZeroes[u(isound)];
            if newNumberOfSamplesThroughLastNonzero > sharedNumberOfSamples {
                sharedNumberOfSamples = newNumberOfSamplesThroughLastNonzero;
            }
        }
        let sharedTimeOfFirstSample = sumOfFirstTimes / me.len() as f64;
        let mut thee = Sound_create(totalNumberOfChannels, sharedMinimumTime, sharedMaximumTime, sharedNumberOfSamples, sharedSamplingPeriod, sharedTimeOfFirstSample)?;
        let mut channelNumber = 0;
        for isound in 1..=me.len() as i64 {
            let sound = me[u(isound)];
            let offset = numberOfInitialZeroes[u(isound)];
            for ichan in 1..=sound.ny {
                channelNumber += 1;
                for isamp in 1..=sound.nx {
                    thee.z[p(channelNumber, isamp + offset)] = sound.z[p(ichan, isamp)];
                }
            }
        }
        Ok(thee)
    })().context(|| "Sounds not combined to stereo.".into())
}
pub fn Sound_checkChannelNumberWithinRange(me: &Sound, channel: i64) -> R<()> {
    if !(channel > 0) { return throw(format!("Your channel number is {}, but it should be positive.", channel)); }
    if !(channel <= me.ny) { return throw(format!("Your channel number is {}, but it should not be greater than my number of channels, which is {}.", channel, me.ny)); }
    Ok(())
}
pub fn Sound_extractChannel(me: &Sound, channel: i64) -> R<Sound> {
    (|| -> R<Sound> {
        Sound_checkChannelNumberWithinRange(me, channel)?;
        let mut you = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        asigna(you.z.row_mut(1 as usize), me.z.row(channel as usize));
        Ok(you)
    })().context(|| format!("{}: channel {} not extracted.", messageName(me), channel))
}
pub fn Sound_extractChannels(me: &Sound, channels: &[i64]) -> R<Sound> {
    (|| -> R<Sound> {
        if !(channels.len() as i64 > 0) { return throw("The number of channels should be greater than 0."); }
        let mut you = Sound_create(channels.len() as i64, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        for ichan in 1..=channels.len() as i64 {
            Sound_checkChannelNumberWithinRange(me, channels[u(ichan)])?;
            asigna(you.z.row_mut(ichan as usize), me.z.row(channels[u(ichan)] as usize));
        }
        Ok(you)
    })().context(|| format!("{}: channels not extracted.", messageName(me)))
}
pub fn Sound_shiftTimesToBetweenZeroAndPhysicalDuration(me: &mut Sound) {
    me.xmin = 0.0;
    me.x1 = 0.5 * me.dx;
    me.xmax = me.nx as f64 * me.dx;
}
pub fn Sound_getRootMeanSquare(me: &Sound, tmin: f64, tmax: f64) -> R<f64> {
    let mut meanOfSquared = 0.0;
    for ichan in 1..=me.ny {
        meanOfSquared += Sampled_getMeanOfSquared(me, tmin, tmax, ichan, 0, false)?;
    }
    Ok(if isdefined(meanOfSquared) { sqrt(meanOfSquared / me.ny as f64) } else { undefined })
}
pub fn Sound_getEnergy(me: &Sound, tmin: f64, tmax: f64) -> R<f64> {
    let mut integralOfSquared = 0.0;
    for ichan in 1..=me.ny {
        integralOfSquared += Sampled_getIntegralOfSquared(me, tmin, tmax, ichan, 0, false)?;
    }
    Ok(if isdefined(integralOfSquared) { integralOfSquared / me.ny as f64 } else { undefined })
}
pub fn Sound_getPower(me: &Sound, tmin: f64, tmax: f64) -> R<f64> {
    let mut meanOfSquared = 0.0;
    for ichan in 1..=me.ny {
        meanOfSquared += Sampled_getMeanOfSquared(me, tmin, tmax, ichan, 0, false)?;
    }
    Ok(if isdefined(meanOfSquared) { meanOfSquared / me.ny as f64 } else { undefined })
}
pub fn Sound_getEnergyInAir(me: &Sound) -> R<f64> {
    let mut integralOfSquared = 0.0;
    for ichan in 1..=me.ny {
        integralOfSquared += Sampled_getIntegralOfSquared(me, 0.0, 0.0, ichan, 0, false)?;
    }
    Ok(if isdefined(integralOfSquared) { integralOfSquared / (400.0 * me.ny as f64) } else { undefined })
}
pub fn Sound_getIntensity_dB(me: &Sound) -> R<f64> {
    let mut meanOfSquared = 0.0;
    for ichan in 1..=me.ny {
        meanOfSquared += Sampled_getMeanOfSquared(me, 0.0, 0.0, ichan, 0, false)?;
    }
    Ok(if isdefined(meanOfSquared) && meanOfSquared != 0.0 { 10.0 * log10(meanOfSquared / (4.0e-10 * me.ny as f64)) } else { undefined })
}
pub fn Sound_getPowerInAir(me: &Sound) -> R<f64> {
    let mut meanOfSquared = 0.0;
    for ichan in 1..=me.ny {
        meanOfSquared += Sampled_getMeanOfSquared(me, 0.0, 0.0, ichan, 0, false)?;
    }
    Ok((if isdefined(meanOfSquared) { meanOfSquared / (400.0 * me.ny as f64) } else { undefined }))
}
pub fn Matrix_to_Sound_mono(me: &Matrix, mut rowNumber: i64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        if rowNumber < 0 {
            rowNumber = me.ny + 1 + rowNumber;
        }
        Melder_clip(1, &mut rowNumber, me.ny);
        asigna(thee.z.row_mut(1 as usize), me.z.row(rowNumber as usize));
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}
pub fn Matrix_to_Sound(me: &Matrix) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Sound.", messageName(me)))
}
pub fn Sound_to_Matrix(me: &Sound) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
// REVISAR: función Melder_iroundDown
pub fn Sound_upsample(me: &Sound) -> R<Sound> {
    (|| -> R<Sound> {
        let antiTurnAround = 1000;
        let sampleRateFactor = 2;
        let numberOfPaddingSides = 2;
        let nfft = Melder_iroundUpToPowerOfTwo(me.nx + antiTurnAround * numberOfPaddingSides);
        let newDx = me.dx / sampleRateFactor as f64;
        let mut thee = Sound_create(me.ny, me.xmin, me.xmax, me.nx * sampleRateFactor, newDx, fma(-0.5, (me.dx - newDx), me.x1))?;
        for ichan in 1..=me.ny {
            let mut data = vec![0.0; (sampleRateFactor * nfft) as usize];
            asigna(part_mut(&mut data, antiTurnAround + 1, antiTurnAround + me.nx), me.z.row(ichan as usize));
            NUMrealft(part_mut(&mut data, 1, nfft), 1);
            let imin = Melder_iroundDown(nfft as f64 * 0.95)?;
            for i in imin + 1..=nfft {
                data[u(i)] *= (nfft - i) as f64 / (nfft - imin) as f64;
            }
            data[u(2)] = 0.0;
            NUMrealft(&mut data, -1);
            let factor = 1.0 / nfft as f64;
            for i in 1..=thee.nx {
                thee.z[p(ichan, i)] = data[u(i + sampleRateFactor * antiTurnAround)] * factor;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not upsampled.", messageName(me)))
}
pub fn Sound_resample(me: &Sound, samplingFrequency: f64, precision: i64) -> R<Sound> {
    let upfactor = samplingFrequency * me.dx;
    if fabs(upfactor - 2.0) < 1e-6 {
        return Ok(Sound_upsample(me)?);
    }
    if fabs(upfactor - 1.0) < 1e-6 {
        return Ok(copia(me));
    }
    (|| -> R<Sound> {
        let numberOfSamples = Melder_iround((me.xmax - me.xmin) * samplingFrequency)?;
        if numberOfSamples < 1 {
            return throw("The resampled Sound would have no samples.");
        }
        let nombre = messageName(me);
        let mut me = me;
        let mut filtered: Sound = Default::default();
        let weNeedAnAntiAliasingFilter = (upfactor < 1.0);
        if weNeedAnAntiAliasingFilter {
            let antiTurnAround = 1000;
            let numberOfPaddingSides = 2;
            let nfft = Melder_iroundUpToPowerOfTwo(me.nx + antiTurnAround * numberOfPaddingSides);
            let mut data = vec![0.0; (nfft) as usize];
            filtered = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
            for ichan in 1..=me.ny {
                for i in 1..=nfft {
                    data[u(i)] = 0.0;
                }
                asigna(part_mut(&mut data, antiTurnAround + 1, antiTurnAround + me.nx), me.z.row(ichan as usize));
                NUMrealft(&mut data, 1);
                for i in Melder_ifloor(upfactor * nfft as f64)?..=nfft {
                    data[u(i)] = 0.0;
                }
                data[u(2)] = 0.0;
                NUMrealft(&mut data, -1);
                let factor = 1.0 / nfft as f64;
                let to = filtered.z.row_mut(ichan as usize);
                for i in 1..=me.nx {
                    to[u(i)] = data[u(i + antiTurnAround)] * factor;
                }
            }
            me = &filtered;
        }
        let mut thee = Sound_create(me.ny, me.xmin, me.xmax, numberOfSamples, 1.0 / samplingFrequency, 0.5 * (me.xmin + me.xmax - (numberOfSamples - 1) as f64 / samplingFrequency))?;
        for ichan in 1..=me.ny {
            if precision <= 1 {
                for i in 1..=numberOfSamples {
                    let mut x = Sampled_indexToX(&thee, i);
                    let mut index = Sampled_xToIndex(me, x);
                    let leftSample = Melder_ifloor(index)?;
                    let fraction = index - leftSample as f64;
                    thee.z[p(ichan, i)] = (if leftSample < 1 || leftSample >= me.nx { 0.0 } else { fma((1.0 - fraction), me.z[p(ichan, leftSample)], fraction * me.z[p(ichan, leftSample + 1)]) });
                }
            } else {
                for i in 1..=numberOfSamples {
                    let x = Sampled_indexToX(&thee, i);
                    let index = Sampled_xToIndex(me, x);
                    thee.z[p(ichan, i)] = NUM_interpolate_sinc(me.z.row(ichan as usize), index, precision);
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not resampled.", messageName(me)))
}
// REVISAR: instrucción: esperaba ; y hay: ( 1 , my nx ) <<= my z . all ( ) ;; instrucción: esperaba ; y hay: nx_silence + 1 , nx ) <<= thy z . all ( ) ;
pub fn Sounds_append(me: &Sound, silenceDuration: f64, thee: &Sound) -> R<Sound> {
    (|| -> R<Sound> {
        let nx_silence = Melder_iround(silenceDuration / me.dx)?;
        let nx = me.nx + nx_silence + thee.nx;
        if me.ny != thee.ny {
            return throw("The numbers of channels are not equal (e.g. one is mono, the other stereo).");
        }
        if me.dx != thee.dx {
            return throw("The sampling frequencies are not equal.");
        }
        let mut him = Sound_create(me.ny, 0.0, nx as f64 * me.dx, nx, me.dx, 0.5 * me.dx)?;
        for c in 1..=me.ny {
            asigna(part_mut(him.z.row_mut(c as usize), 1, me.nx), me.z.row(c as usize));
            asigna(part_mut(him.z.row_mut(c as usize), me.nx + nx_silence + 1, nx), thee.z.row(c as usize));
        }
        Ok(him)
    })().context(|| format!("{} & {}: not appended.", messageName(me), messageName(thee)))
}
pub fn Sounds_concatenate(list: &[&Sound], overlapTime: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut sharedNumberOfChannels = 0;
        let mut totalNumberOfSamples = 0;
        let mut sharedTimeStep = 0.0;
        for i in 1..=list.len() as i64 {
            let sound = list[u(i)];
            if sharedNumberOfChannels == 0 {
                sharedNumberOfChannels = sound.ny;
            } else if sound.ny != sharedNumberOfChannels {
                return throw("To concatenate sounds, their numbers of channels (mono, stereo) should be equal.");
            }
            if sharedTimeStep == 0.0 {
                sharedTimeStep = sound.dx;
            } else if sound.dx != sharedTimeStep {
                return throw("To concatenate sounds, their sampling frequencies should be equal.\nYou could resample one or more of the sounds before concatenating.");
            }
            totalNumberOfSamples += sound.nx;
        }
        let numberOfSmoothingSamples = Melder_iround(overlapTime / sharedTimeStep)?;
        totalNumberOfSamples -= numberOfSmoothingSamples * (list.len() as i64 - 1);
        if !(totalNumberOfSamples > 0) { return throw("The joint overlap should not exceed the total duration of the sounds.\nChoose a shorter overlap time."); }
        let mut thee = Sound_create(sharedNumberOfChannels, 0.0, totalNumberOfSamples as f64 * sharedTimeStep, totalNumberOfSamples, sharedTimeStep, 0.5 * sharedTimeStep)?;
        let mut smoother: Vec<f64> = Default::default();
        if numberOfSmoothingSamples > 0 {
            smoother = vec![0.0; (numberOfSmoothingSamples) as usize];
            let factor = NUMpi / numberOfSmoothingSamples as f64;
            for i in 1..=numberOfSmoothingSamples {
                smoother[u(i)] = fma(-0.5, cos(factor * (i as f64 - 0.5)), 0.5);
            }
        }
        let mut sampleOffset = 0;
        for i in 1..=list.len() as i64 {
            let sound = list[u(i)];
            if numberOfSmoothingSamples > 2 * sound.nx {
                return throw("At least one of the sounds is shorter than twice the overlap time.\nChoose a shorter overlap time.");
            }
            let thisIsTheFirstSound = (i == 1);
            let thisIsTheLastSound = (i == list.len() as i64);
            let weNeedSmoothingAtTheStartOfThisSound = !thisIsTheFirstSound;
            let weNeedSmoothingAtTheEndOfThisSound = !thisIsTheLastSound;
            let numberOfSmoothingSamplesAtTheStartOfThisSound = (if weNeedSmoothingAtTheStartOfThisSound { numberOfSmoothingSamples } else { 0 });
            let numberOfSmoothingSamplesAtTheEndOfThisSound = (if weNeedSmoothingAtTheEndOfThisSound { numberOfSmoothingSamples } else { 0 });
            for channel in 1..=sharedNumberOfChannels {
                let mut j = 1;
                let mut mySample = 1;
                let mut thySample = mySample + sampleOffset;
                while j <= numberOfSmoothingSamplesAtTheStartOfThisSound {
                    thee.z[p(channel, thySample)] = fma(sound.z[p(channel, mySample)], smoother[u(j)], thee.z[p(channel, thySample)]);
                    j += 1; mySample += 1; thySample += 1;
                }
                asigna(part_mut(thee.z.row_mut(channel as usize), sampleOffset + 1 + numberOfSmoothingSamplesAtTheStartOfThisSound, sampleOffset + sound.nx - numberOfSmoothingSamplesAtTheEndOfThisSound), part(&sound.z.row(channel as usize), 1 + numberOfSmoothingSamplesAtTheStartOfThisSound, sound.nx - numberOfSmoothingSamplesAtTheEndOfThisSound));
                let mut j = 1;
                let mut mySample = sound.nx - numberOfSmoothingSamplesAtTheEndOfThisSound + 1;
                let mut thySample = mySample + sampleOffset;
                while j <= numberOfSmoothingSamplesAtTheEndOfThisSound {
                    thee.z[p(channel, thySample)] = sound.z[p(channel, mySample)] * smoother[u(numberOfSmoothingSamplesAtTheEndOfThisSound + 1 - j)];
                    j += 1; mySample += 1; thySample += 1;
                }
            }
            sampleOffset += sound.nx - numberOfSmoothingSamplesAtTheEndOfThisSound;
        }
        Ok(thee)
    })().context(|| "Sounds not concatenated.".into())
}
// REVISAR: función Melder_crash
pub fn Sounds_convolve(me: &Sound, thee: &Sound, scaling: kSounds_convolve_scaling, signalOutsideTimeDomain: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| -> R<Sound> {
        if me.ny > 1 && thee.ny > 1 && me.ny != thee.ny {
            return throw("The numbers of channels of the two sounds have to be equal or 1.");
        }
        if me.dx != thee.dx {
            return throw("The sampling frequencies of the two sounds have to be equal.");
        }
        let n1 = me.nx;
        let n2 = thee.nx;
        let n3 = n1 + n2 - 1;
        let nfft = Melder_iroundUpToPowerOfTwo(n3);
        let mut data1 = vec![0.0; (nfft) as usize];
        let mut data2 = vec![0.0; (nfft) as usize];
        let numberOfChannels = max(me.ny, thee.ny);
        let mut him = Sound_create(numberOfChannels, me.xmin + thee.xmin, me.xmax + thee.xmax, n3, me.dx, me.x1 + thee.x1)?;
        for channel in 1..=numberOfChannels {
            let a = me.z.row((if me.ny == 1 { 1 } else { channel }) as usize);
            for i in (0 + 1..=n1).rev() {
                data1[u(i)] = a[u(i)];
            }
            for i in n1 + 1..=nfft {
                data1[u(i)] = 0.0;
            }
            let a = thee.z.row((if thee.ny == 1 { 1 } else { channel }) as usize);
            for i in (0 + 1..=n2).rev() {
                data2[u(i)] = a[u(i)];
            }
            for i in n2 + 1..=nfft {
                data2[u(i)] = 0.0;
            }
            NUMrealft(&mut data1, 1);
            NUMrealft(&mut data2, 1);
            data2[u(1)] *= data1[u(1)];
            data2[u(2)] *= data1[u(2)];
            let mut i = 3;
            while i <= nfft {
                let temp = fma(data1[u(i)], data2[u(i)], -(data1[u(i + 1)] * data2[u(i + 1)]));
                data2[u(i + 1)] = fma(data1[u(i)], data2[u(i + 1)], data1[u(i + 1)] * data2[u(i)]);
                data2[u(i)] = temp;
                i += 2;
            }
            NUMrealft(&mut data2, -1);
            let a = him.z.row_mut(channel as usize);
            for i in 1..=n3 {
                a[u(i)] = data2[u(i)];
            }
        }
        match signalOutsideTimeDomain {
            kSounds_convolve_signalOutsideTimeDomain::ZERO => {
                {}
            }
            kSounds_convolve_signalOutsideTimeDomain::SIMILAR => {
                {
                    for channel in 1..=numberOfChannels {
                        let a = him.z.row_mut(channel as usize);
                        let edge = min(n1, n2) as f64;
                        for i in 1..edge as i64 {
                            let factor = edge / i as f64;
                            a[u(i)] *= factor;
                            a[u(n3 + 1 - i)] *= factor;
                        }
                    }
                }
            }
            _ => {
                Melder_crash(format!("Sounds_convolve: unimplemented outside-time-domain strategy {}", signalOutsideTimeDomain.0 as i64));
            }
        }
        match scaling {
            kSounds_convolve_scaling::INTEGRAL => {
                {
                    Vector_multiplyByScalar(&mut him, me.dx / nfft as f64);
                }
            }
            kSounds_convolve_scaling::SUM => {
                {
                    Vector_multiplyByScalar(&mut him, 1.0 / nfft as f64);
                }
            }
            kSounds_convolve_scaling::NORMALIZE => {
                {
                    let normalizationFactor = Matrix_getNorm(me) * Matrix_getNorm(thee);
                    if normalizationFactor != 0.0 {
                        Vector_multiplyByScalar(&mut him, 1.0 / nfft as f64 / normalizationFactor);
                    }
                }
            }
            kSounds_convolve_scaling::PEAK_099 => {
                {
                    Vector_scale(&mut him, 0.99)?;
                }
            }
            _ => {
                Melder_crash(format!("Sounds_convolve: unimplemented scaling {}", scaling.0 as i64));
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: not convolved.", messageName(me), messageName(thee)))
}
// REVISAR: función Melder_crash; instrucción: esperaba ; y hay: ++ ) { double * const a = & his z [ channel ]; nombre a
pub fn Sounds_crossCorrelate(me: &Sound, thee: &Sound, scaling: kSounds_convolve_scaling, signalOutsideTimeDomain: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| -> R<Sound> {
        if !(me.ny == 1 || thee.ny == 1 || me.ny == thee.ny) { return throw("The numbers of channels of the two sounds have to be equal or 1."); }
        if !(me.dx == thee.dx) { return throw("The sampling frequencies of the two sounds have to be equal."); }
        let numberOfChannels = max(me.ny, thee.ny);
        let n1 = me.nx;
        let n2 = thee.nx;
        let n3 = n1 + n2 - 1;
        let nfft = Melder_iroundUpToPowerOfTwo(n3);
        let mut data1 = vec![0.0; (nfft) as usize];
        let mut data2 = vec![0.0; (nfft) as usize];
        let my_xlast = fma((n1 - 1) as f64, me.dx, me.x1);
        let mut him = Sound_create(numberOfChannels, thee.xmin - me.xmax, thee.xmax - me.xmin, n3, me.dx, thee.x1 - my_xlast)?;
        for channel in 1..=numberOfChannels {
            let a = me.z.row((if me.ny == 1 { 1 } else { channel }) as usize);
            for i in (0 + 1..=n1).rev() {
                data1[u(i)] = a[u(i)];
            }
            for i in n1 + 1..=nfft {
                data1[u(i)] = 0.0;
            }
            let a = thee.z.row((if thee.ny == 1 { 1 } else { channel }) as usize);
            for i in (0 + 1..=n2).rev() {
                data2[u(i)] = a[u(i)];
            }
            for i in n2 + 1..=nfft {
                data2[u(i)] = 0.0;
            }
            NUMrealft(&mut data1, 1);
            NUMrealft(&mut data2, 1);
            data2[u(1)] *= data1[u(1)];
            data2[u(2)] *= data1[u(2)];
            let mut i = 3;
            while i <= nfft {
                let temp = fma(data1[u(i)], data2[u(i)], data1[u(i + 1)] * data2[u(i + 1)]);
                data2[u(i + 1)] = fma(data1[u(i)], data2[u(i + 1)], -(data1[u(i + 1)] * data2[u(i)]));
                data2[u(i)] = temp;
                i += 2;
            }
            NUMrealft(&mut data2, -1);
            let a = him.z.row_mut(channel as usize);
            for i in 1..n1 {
                a[u(i)] = data2[u(i + (nfft - (n1 - 1)))];
            }
            for i in 1..=n2 {
                a[u(i + (n1 - 1))] = data2[u(i)];
            }
        }
        match signalOutsideTimeDomain {
            kSounds_convolve_signalOutsideTimeDomain::ZERO => {
                {}
            }
            kSounds_convolve_signalOutsideTimeDomain::SIMILAR => {
                {
                    for channel in 1..=numberOfChannels {
                        let a = him.z.row_mut(channel as usize);
                        let edge = min(n1, n2) as f64;
                        for i in 1..edge as i64 {
                            let factor = edge / i as f64;
                            a[u(i)] *= factor;
                            a[u(n3 + 1 - i)] *= factor;
                        }
                    }
                }
            }
            _ => {
                Melder_crash(format!("Sounds_crossCorrelate: unimplemented outside-time-domain strategy {}", signalOutsideTimeDomain.0 as i64));
            }
        }
        match scaling {
            kSounds_convolve_scaling::INTEGRAL => {
                {
                    Vector_multiplyByScalar(&mut him, me.dx / nfft as f64);
                }
            }
            kSounds_convolve_scaling::SUM => {
                {
                    Vector_multiplyByScalar(&mut him, 1.0 / nfft as f64);
                }
            }
            kSounds_convolve_scaling::NORMALIZE => {
                {
                    let normalizationFactor = Matrix_getNorm(me) * Matrix_getNorm(thee);
                    if normalizationFactor != 0.0 {
                        Vector_multiplyByScalar(&mut him, 1.0 / nfft as f64 / normalizationFactor);
                    }
                }
            }
            kSounds_convolve_scaling::PEAK_099 => {
                {
                    Vector_scale(&mut him, 0.99)?;
                }
            }
            _ => {
                Melder_crash(format!("Sounds_crossCorrelate: unimplemented scaling {}", scaling.0 as i64));
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: not cross-correlated.", messageName(me), messageName(thee)))
}
// REVISAR: función Melder_crash
pub fn Sound_autoCorrelate(me: &Sound, scaling: kSounds_convolve_scaling, signalOutsideTimeDomain: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| -> R<Sound> {
        let numberOfChannels = me.ny;
        let n1 = me.nx;
        let n2 = n1 + n1 - 1;
        let nfft = Melder_iroundUpToPowerOfTwo(n2);
        let mut data = vec![0.0; (nfft) as usize];
        let my_xlast = fma((n1 - 1) as f64, me.dx, me.x1);
        let mut thee = Sound_create(numberOfChannels, me.xmin - me.xmax, me.xmax - me.xmin, n2, me.dx, me.x1 - my_xlast)?;
        for channel in 1..=numberOfChannels {
            let a = me.z.row(channel as usize);
            for i in (0 + 1..=n1).rev() {
                data[u(i)] = a[u(i)];
            }
            for i in n1 + 1..=nfft {
                data[u(i)] = 0.0;
            }
            NUMrealft(&mut data, 1);
            data[u(1)] *= data[u(1)];
            data[u(2)] *= data[u(2)];
            let mut i = 3;
            while i <= nfft {
                data[u(i)] = fma(data[u(i)], data[u(i)], data[u(i + 1)] * data[u(i + 1)]);
                data[u(i + 1)] = 0.0;
                i += 2;
            }
            NUMrealft(&mut data, -1);
            let a = thee.z.row_mut(channel as usize);
            for i in 1..n1 {
                a[u(i)] = data[u(i + (nfft - (n1 - 1)))];
            }
            for i in 1..=n1 {
                a[u(i + (n1 - 1))] = data[u(i)];
            }
        }
        match signalOutsideTimeDomain {
            kSounds_convolve_signalOutsideTimeDomain::ZERO => {
                {}
            }
            kSounds_convolve_signalOutsideTimeDomain::SIMILAR => {
                {
                    for channel in 1..=numberOfChannels {
                        let a = thee.z.row_mut(channel as usize);
                        let edge = n1 as f64;
                        for i in 1..edge as i64 {
                            let factor = edge / i as f64;
                            a[u(i)] *= factor;
                            a[u(n2 + 1 - i)] *= factor;
                        }
                    }
                }
            }
            _ => {
                Melder_crash(format!("Sounds_autoCorrelate: unimplemented outside-time-domain strategy {}", signalOutsideTimeDomain.0 as i64));
            }
        }
        match scaling {
            kSounds_convolve_scaling::INTEGRAL => {
                {
                    Vector_multiplyByScalar(&mut thee, me.dx / nfft as f64);
                }
            }
            kSounds_convolve_scaling::SUM => {
                {
                    Vector_multiplyByScalar(&mut thee, 1.0 / nfft as f64);
                }
            }
            kSounds_convolve_scaling::NORMALIZE => {
                {
                    let normalizationFactor = Matrix_getNorm(me) * Matrix_getNorm(me);
                    if normalizationFactor != 0.0 {
                        Vector_multiplyByScalar(&mut thee, 1.0 / nfft as f64 / normalizationFactor);
                    }
                }
            }
            kSounds_convolve_scaling::PEAK_099 => {
                {
                    Vector_scale(&mut thee, 0.99)?;
                }
            }
            _ => {
                Melder_crash(format!("Sounds_autoCorrelate: unimplemented scaling {}", scaling.0 as i64));
            }
        }
        Ok(thee)
    })().context(|| format!("{}: autocorrelation not computed.", messageName(me)))
}
pub fn interpolate(me: &Sound, i1: i64, channel: i64) -> f64 {
    let i2 = i1 + 1;
    let x1 = Sampled_indexToX(me, i1);
    let x2 = Sampled_indexToX(me, i2);
    let y1 = me.z[p(channel, i1)];
    let y2 = me.z[p(channel, i2)];
    x1 + (x2 - x1) * y1 / (y1 - y2)
}
pub fn Sound_getNearestZeroCrossing(me: &Sound, position: f64, channel: i64) -> R<f64> {
    let amplitude = me.z.row(channel as usize);
    let leftSample = Sampled_xToLowIndex(me, position)?;
    let rightSample = leftSample + 1;
    if leftSample >= 1 && rightSample <= me.nx && (amplitude[u(leftSample)] >= 0.0) != (amplitude[u(rightSample)] >= 0.0) {
        return Ok(interpolate(me, leftSample, channel));
    }
    let mut ileft = 0;
    let mut iright = 0;
    let mut leftZero = 0.0;
    let mut rightZero = 0.0;
    if leftSample > me.nx {
        return Ok(undefined);
    }
    ileft = leftSample - 1;
    while ileft >= 1 {
        if (amplitude[u(ileft)] >= 0.0) != (amplitude[u(ileft + 1)] >= 0.0) {
            leftZero = interpolate(me, ileft, channel);
            break;
        }
        ileft -= 1;
    }
    if rightSample < 1 {
        return Ok(undefined);
    }
    iright = rightSample + 1;
    while iright <= me.nx {
        if (amplitude[u(iright)] >= 0.0) != (amplitude[u(iright - 1)] >= 0.0) {
            rightZero = interpolate(me, iright - 1, channel);
            break;
        }
        iright += 1;
    }
    if ileft < 1 && iright > me.nx {
        return Ok(undefined);
    }
    Ok(if ileft < 1 { rightZero } else { if iright > me.nx { leftZero } else { if position - leftZero < rightZero - position { leftZero } else { rightZero } } })
}
pub fn Sound_setZero(me: &mut Sound, mut tmin_in: f64, mut tmax_in: f64, roundTimesToNearestZeroCrossing: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin_in, &mut tmax_in);
    Function_intersectRangeWithDomain(me, &mut tmin_in, &mut tmax_in);
    for channel in 1..=me.ny {
        let mut tmin = tmin_in;
        let mut tmax = tmax_in;
        if roundTimesToNearestZeroCrossing {
            if tmin > me.xmin {
                tmin = Sound_getNearestZeroCrossing(me, tmin_in, channel)?;
            }
            if tmax < me.xmax {
                tmax = Sound_getNearestZeroCrossing(me, tmax_in, channel)?;
            }
        }
        if isundef(tmin) {
            tmin = me.xmin;
        }
        if isundef(tmax) {
            tmax = me.xmax;
        }
        let mut imin = 0;
        let mut imax = 0;
        Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax);
        for i in imin..=imax {
            me.z[p(channel, i)] = 0.0;
        }
    }
    Ok(())
}
// REVISAR: función round; nombre INT32_MAX
pub fn Sound_createAsPureTone(numberOfChannels: i64, startingTime: f64, endTime: f64, sampleRate: f64, frequency: f64, amplitude: f64, fadeInDuration: f64, fadeOutDuration: f64) -> R<Sound> {
    (|| -> R<Sound> {
        if !(numberOfChannels >= 1) { return throw("The number of channels should be at least 1."); }
        let numberOfSamples_real = round((endTime - startingTime) * sampleRate);
        if numberOfSamples_real > INT32_MAX as f64 {
            return throw(format!("Cannot create sounds with more than {} samples, because they cannot be saved to disk.", ftoa::big_integer(INT32_MAX)));
        }
        let mut me = Sound_create(numberOfChannels, startingTime, endTime, numberOfSamples_real as i64, 1.0 / sampleRate, startingTime + 0.5 / sampleRate)?;
        for isamp in 1..=me.nx {
            let time = fma((isamp - 1) as f64, me.dx, me.x1);
            let mut value = amplitude * sin(2.0 * NUMpi * frequency * time);
            let timeFromStart = time - startingTime;
            if timeFromStart < fadeInDuration {
                value *= fma(-0.5, cos(NUMpi * timeFromStart / fadeInDuration), 0.5);
            }
            let timeFromEnd = endTime - time;
            if timeFromEnd < fadeOutDuration {
                value *= fma(-0.5, cos(NUMpi * timeFromEnd / fadeOutDuration), 0.5);
            }
            for ichan in 1..=me.ny {
                me.z[p(ichan, isamp)] = value;
            }
        }
        Ok(me)
    })().context(|| "Sound not created from tone complex.".into())
}
// REVISAR: nombre Sound_TONE_COMPLEX_SINE
pub fn Sound_createAsToneComplex(startTime: f64, endTime: f64, samplingFrequency: f64, phase: i64, frequencyStep: f64, mut firstFrequency: f64, mut ceiling: f64, mut numberOfComponents: i64) -> R<Sound> {
    (|| -> R<Sound> {
        if frequencyStep == 0.0 {
            return throw("The frequency step should not be zero.");
        }
        if firstFrequency <= 0.0 {
            firstFrequency = frequencyStep;
        }
        let firstOmega = 2.0 * NUMpi * firstFrequency;
        let omegaStep = 2.0 * NUMpi * frequencyStep;
        let nyquistFrequency = 0.5 * samplingFrequency;
        if ceiling <= 0.0 || ceiling > nyquistFrequency {
            ceiling = nyquistFrequency;
        }
        let maximumNumberOfComponents = Melder_ifloor((ceiling - firstFrequency) / frequencyStep)? + 1;
        if numberOfComponents <= 0 || numberOfComponents > maximumNumberOfComponents {
            numberOfComponents = maximumNumberOfComponents;
        }
        if numberOfComponents < 1 {
            return throw("There would be zero sine waves.");
        }
        let factor = 0.99 / numberOfComponents as f64;
        let mut me = Sound_create(1, startTime, endTime, Melder_iround((endTime - startTime) * samplingFrequency)?, 1.0 / samplingFrequency, startTime + 0.5 / samplingFrequency)?;
        for isamp in 1..=me.nx {
            let t = Sampled_indexToX(&me, isamp);
            let omegaStepT = omegaStep * t;
            let firstOmegaT = firstOmega * t;
            let mut value = Largo::from(0.0);
            if phase == Sound_TONE_COMPLEX_SINE {
                for icomp in 1..=numberOfComponents {
                    value += Largo::from(sin(fma((icomp - 1) as f64, omegaStepT, firstOmegaT)));
                }
            } else {
                for icomp in 1..=numberOfComponents {
                    value += Largo::from(cos(fma((icomp - 1) as f64, omegaStepT, firstOmegaT)));
                }
            }
            me.z[p(1, isamp)] = value.f64() * factor;
        }
        Ok(me)
    })().context(|| "Sound not created as tone complex.".into())
}
pub fn Sound_multiplyByWindow(me: &mut Sound, windowShape: kSound_windowShape) {
    for ichan in 1..=me.ny {
        let n = me.nx;
        let channel = me.z.row_mut(ichan as usize);
        match windowShape {
            kSound_windowShape::RECTANGULAR => {
                {}
            }
            kSound_windowShape::TRIANGULAR => {
                {
                    for i in 1..=n {
                        let mut phase = (i as f64 - 0.5) / n as f64;
                        channel[u(i)] *= 1.0 - fabs(fma(2.0, phase, -1.0));
                    }
                }
            }
            kSound_windowShape::PARABOLIC => {
                {
                    for i in 1..=n {
                        let mut phase = (i as f64 - 0.5) / n as f64;
                        channel[u(i)] *= fma(-fma(2.0, phase, -1.0), fma(2.0, phase, -1.0), 1.0);
                    }
                }
            }
            kSound_windowShape::HANNING => {
                {
                    for i in 1..=n {
                        let mut phase = (i as f64 - 0.5) / n as f64;
                        channel[u(i)] *= 0.5 * (1.0 - cos(2.0 * NUMpi * phase));
                    }
                }
            }
            kSound_windowShape::HAMMING => {
                {
                    for i in 1..=n {
                        let mut phase = (i as f64 - 0.5) / n as f64;
                        channel[u(i)] *= fma(-0.46, cos(2.0 * NUMpi * phase), 0.54);
                    }
                }
            }
            kSound_windowShape::GAUSSIAN_1 => {
                {
                    let mut imid = 0.5 * (n + 1) as f64;
                    let mut edge = exp(-3.0);
                    let mut onebyedge1 = 1.0 / (1.0 - edge);
                    for i in 1..=n {
                        let mut phase = (i as f64 - imid) / n as f64;
                        channel[u(i)] *= (exp(-12.0 * phase * phase) - edge) * onebyedge1;
                    }
                }
            }
            kSound_windowShape::GAUSSIAN_2 => {
                {
                    let mut imid = 0.5 * (n + 1) as f64;
                    let mut edge = exp(-12.0);
                    let mut onebyedge1 = 1.0 / (1.0 - edge);
                    for i in 1..=n {
                        let mut phase = (i as f64 - imid) / n as f64;
                        channel[u(i)] *= (exp(-48.0 * phase * phase) - edge) * onebyedge1;
                    }
                }
            }
            kSound_windowShape::GAUSSIAN_3 => {
                {
                    let mut imid = 0.5 * (n + 1) as f64;
                    let mut edge = exp(-27.0);
                    let mut onebyedge1 = 1.0 / (1.0 - edge);
                    for i in 1..=n {
                        let mut phase = (i as f64 - imid) / n as f64;
                        channel[u(i)] *= (exp(-108.0 * phase * phase) - edge) * onebyedge1;
                    }
                }
            }
            kSound_windowShape::GAUSSIAN_4 => {
                {
                    let mut imid = 0.5 * (n + 1) as f64;
                    let mut edge = exp(-48.0);
                    let mut onebyedge1 = 1.0 / (1.0 - edge);
                    for i in 1..=n {
                        let mut phase = (i as f64 - imid) / n as f64;
                        channel[u(i)] *= (exp(-192.0 * phase * phase) - edge) * onebyedge1;
                    }
                }
            }
            kSound_windowShape::GAUSSIAN_5 => {
                {
                    let mut imid = 0.5 * (n + 1) as f64;
                    let edge = exp(-75.0);
                    let onebyedge1 = 1.0 / (1.0 - edge);
                    for i in 1..=n {
                        let mut phase = (i as f64 - imid) / n as f64;
                        channel[u(i)] *= (exp(-300.0 * phase * phase) - edge) * onebyedge1;
                    }
                }
            }
            kSound_windowShape::KAISER_1 => {
                {
                    let mut imid = 0.5 * (n + 1) as f64;
                    let mut factor = 1.0 / NUMbessel_i0_f(2.0 * NUMpi);
                    for i in 1..=n {
                        let mut phase = 2.0 * (i as f64 - imid) / n as f64;
                        let mut root = fma(-phase, phase, 1.0);
                        channel[u(i)] *= if root <= 0.0 { 0.0 } else { factor * NUMbessel_i0_f(2.0 * NUMpi * sqrt(root)) };
                    }
                }
            }
            kSound_windowShape::KAISER_2 => {
                {
                    let imid = 0.5 * (n + 1) as f64;
                    let factor = 1.0 / NUMbessel_i0_f(fma(2.0 * NUMpi, NUMpi, 0.5));
                    for i in 1..=n {
                        let phase = 2.0 * (i as f64 - imid) / n as f64;
                        let root = fma(-phase, phase, 1.0);
                        channel[u(i)] *= if root <= 0.0 { 0.0 } else { factor * NUMbessel_i0_f(fma(2.0 * NUMpi, NUMpi, 0.5) * sqrt(root)) };
                    }
                }
            }
            _ => {
                {}
            }
        }
    }
}
pub fn Sound_scaleIntensity(me: &mut Sound, newAverageIntensity: f64) -> R<()> {
    let currentIntensity = Sound_getIntensity_dB(me)?;
    if isundef(currentIntensity) {
        return Ok(());
    }
    let factor = pow(10.0, (newAverageIntensity - currentIntensity) / 20.0);
    for v_ in &mut me.z.cells.iter_mut() { *v_ *= factor; }
    Ok(())
}
pub fn Sound_overrideSamplingFrequency(me: &mut Sound, newSamplingFrequency: f64) {
    me.dx = 1.0 / newSamplingFrequency;
    me.x1 = fma(0.5, me.dx, me.xmin);
    me.xmax = fma(me.nx as f64, me.dx, me.xmin);
}
pub fn Sound_extractPart(me: &Sound, mut tmin: f64, mut tmax: f64, windowShape: kSound_windowShape, relativeWidth: f64, preserveTimes: bool) -> R<Sound> {
    (|| -> R<Sound> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        if relativeWidth != 1.0 {
            let margin = 0.5 * (relativeWidth - 1.0) * (tmax - tmin);
            tmin -= margin;
            tmax += margin;
        }
        let itmin = 1 + Melder_iceiling((tmin - me.x1) / me.dx)?;
        let itmax = 1 + Melder_ifloor((tmax - me.x1) / me.dx)?;
        if !(itmax >= itmin) { return throw("Extracted Sound would contain no samples."); }
        let mut thee = Sound_create(me.ny, tmin, tmax, itmax - itmin + 1, me.dx, fma((itmin - 1) as f64, me.dx, me.x1))?;
        if !preserveTimes {
            thee.xmin = 0.0;
            thee.xmax -= tmin;
            thee.x1 -= tmin;
        }
        for ichan in 1..=me.ny {
            let itmin_clipped = Melder_clippedLeft(1, itmin);
            let itmax_clipped = Melder_clippedRight(itmax, me.nx);
            asigna(part_mut(thee.z.row_mut(ichan as usize), 1 - itmin + itmin_clipped, 1 - itmin + itmax_clipped), part(&me.z.row(ichan as usize), itmin_clipped, itmax_clipped));
        }
        Sound_multiplyByWindow(&mut thee, windowShape);
        Ok(thee)
    })().context(|| format!("{}: part not extracted.", messageName(me)))
}
pub fn Sound_extractPartForOverlap(me: &Sound, mut tmin: f64, mut tmax: f64, overlap: f64) -> R<Sound> {
    (|| -> R<Sound> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        if overlap > 0.0 {
            let margin = 0.5 * overlap;
            tmin -= margin;
            tmax += margin;
        }
        Melder_clipLeft(me.xmin, &mut tmin);
        Melder_clipRight(&mut tmax, me.xmax);
        let itmin = 1 + Melder_iceiling((tmin - me.x1) / me.dx)?;
        let itmax = 1 + Melder_ifloor((tmax - me.x1) / me.dx)?;
        if !(itmax >= itmin) { return throw("Extracted Sound would contain no samples."); }
        let mut thee = Sound_create(me.ny, tmin, tmax, itmax - itmin + 1, me.dx, fma((itmin - 1) as f64, me.dx, me.x1))?;
        thee.xmin = 0.0;
        thee.xmax -= tmin;
        thee.x1 -= tmin;
        for ichan in 1..=me.ny {
            let itmin_clipped = Melder_clippedLeft(1, itmin);
            let itmax_clipped = Melder_clippedRight(itmax, me.nx);
            asigna(part_mut(thee.z.row_mut(ichan as usize), 1 - itmin + itmin_clipped, 1 - itmin + itmax_clipped), part(&me.z.row(ichan as usize), itmin_clipped, itmax_clipped));
        }
        Ok(thee)
    })().context(|| format!("{}: part not extracted.", messageName(me)))
}
pub fn Sound_filterWithFormants(me: &mut Sound, mut tmin: f64, mut tmax: f64, numberOfFormants: i64, formant: &[f64], bandwidth: &[f64]) -> R<()> {
    (|| -> R<()> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let mut itmin = 0;
        let mut itmax = 0;
        let n = Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax);
        if !(n >= 3) { return throw("Sound too short."); }
        for ichan in 1..=me.ny {
            let dx = me.dx;
            let window = part_mut(me.z.row_mut(ichan as usize), itmin, itmax);
            VECdeemphasize_f_inplace(window, dx, 50.0);
            for iformant in 1..=numberOfFormants {
                VECfilterSecondOrderSection_fb_inplace(window, dx, formant[u(iformant)], bandwidth[u(iformant)]);
            }
        }
        Matrix_scaleAbsoluteExtremum(me, 0.99);
        Ok(())
    })().context(|| format!("{}: not filtered.", messageName(me)))
}
pub fn Sound_filter_oneFormant(me: &Sound, frequency: f64, bandwidth: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_filterWithOneFormantInplace(&mut thee, frequency, bandwidth);
        Ok(thee)
    })().context(|| format!("{}: not filtered (one formant).", messageName(me)))
}
pub fn Sound_filterWithOneFormantInplace(me: &mut Sound, frequency: f64, bandwidth: f64) {
    for ichan in 1..=me.ny {
        let dx = me.dx;
        VECfilterSecondOrderSection_fb_inplace(me.z.row_mut(ichan as usize), dx, frequency, bandwidth);
    }
    Matrix_scaleAbsoluteExtremum(me, 0.99);
}
pub fn Sound_computeEmphasisFactor(me: &Sound, cutoffFrequency: f64) -> f64 {
    exp(-NUM2pi * cutoffFrequency * me.dx)
}
pub fn Sound_preEmphasize_inplace(me: &mut Sound, cutoffFrequency: f64) {
    let emphasisFactor = Sound_computeEmphasisFactor(me, cutoffFrequency);
    if emphasisFactor != 0.0 {
        for channel in 1..=me.ny {
            let nx = me.nx;
            let s = me.z.row_mut(channel as usize);
            for i in (2..=nx).rev() {
                s[u(i)] = fma(-emphasisFactor, s[u(i - 1)], s[u(i)]);
            }
        }
    }
}
pub fn Sound_deEmphasize_inplace(me: &mut Sound, cutoffFrequency: f64) {
    let emphasisFactor = Sound_computeEmphasisFactor(me, cutoffFrequency);
    if emphasisFactor != 0.0 {
        for channel in 1..=me.ny {
            let nx = me.nx;
            let s = me.z.row_mut(channel as usize);
            for i in 2..=nx {
                s[u(i)] = fma(emphasisFactor, s[u(i - 1)], s[u(i)]);
            }
        }
    }
}
pub fn Sound_filter_preemphasis(me: &Sound, frequency: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_preEmphasize_inplace(&mut thee, frequency);
        Matrix_scaleAbsoluteExtremum(&mut thee, 0.99);
        Ok(thee)
    })().context(|| format!("{}: not filtered (pre-emphasis).", messageName(me)))
}
pub fn Sound_filter_deemphasis(me: &Sound, frequency: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_deEmphasize_inplace(&mut thee, frequency);
        Matrix_scaleAbsoluteExtremum(&mut thee, 0.99);
        Ok(thee)
    })().context(|| format!("{}: not filtered (de-emphasis).", messageName(me)))
}
// REVISAR: instrucción: esperaba ; y hay: ++ ) { double * const amp = & my z [ channel ]; nombre amp
pub fn Sound_reverse(me: &mut Sound, mut tmin: f64, mut tmax: f64) {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    let n = Sampled_getWindowSamples(me, tmin, tmax, &mut itmin, &mut itmax) / 2;
    for channel in 1..=me.ny {
        let amp = me.z.row_mut(channel as usize);
        for i in 0..n {
            amp.swap(u(itmin + i), u(itmax - i));
        }
    }
}
pub fn Sounds_crossCorrelate_short(me: &Sound, thee: &Sound, tmin: f64, tmax: f64, normalize: bool) -> R<Sound> {
    (|| -> R<Sound> {
        if me.dx != thee.dx {
            return throw("Sampling frequencies are not equal.");
        }
        if me.ny != thee.ny {
            return throw("Numbers of channels are not equal.");
        }
        let dt = me.dx;
        let mut dphase = (thee.x1 - me.x1) / dt;
        dphase -= Melder_roundDown(dphase);
        let i1 = Melder_iceiling(tmin / dt - dphase)?;
        let i2 = Melder_ifloor(tmax / dt - dphase)?;
        let nt = i2 - i1 + 1;
        if nt < 1 {
            return throw("Window too small.");
        }
        let t1 = (dphase + i1 as f64) * dt;
        let mut him = Sound_create(1, tmin, tmax, nt, dt, t1)?;
        for i in 1..=nt {
            let di = i - 1 + i1;
            for ime in 1..=me.nx {
                if ime + di < 1 {
                    continue;
                }
                if ime + di > thee.nx {
                    break;
                }
                for channel in 1..=me.ny {
                    him.z[p(1, i)] = fma(me.z[p(channel, ime)], thee.z[p(channel, ime + di)], him.z[p(1, i)]);
                }
            }
        }
        if normalize {
            let mut mypower = Largo::from(0.0);
            let mut thypower = Largo::from(0.0);
            for channel in 1..=me.ny {
                for i in 1..=me.nx {
                    let mut value = me.z[p(channel, i)];
                    mypower += Largo::from(value * value);
                }
                for i in 1..=thee.nx {
                    let value = thee.z[p(channel, i)];
                    thypower += Largo::from(value * value);
                }
            }
            if mypower != 0.0 && thypower != 0.0 {
                let mut factor = 1.0 / (sqrt(mypower.f64()) * sqrt(thypower.f64()));
                for i in 1..=nt {
                    him.z[p(1, i)] *= factor;
                }
            }
        } else {
            let factor = dt / me.ny as f64;
            for i in 1..=nt {
                him.z[p(1, i)] *= factor;
            }
        }
        Ok(him)
    })().context(|| format!("{}: not cross-correlated.", messageName(me)))
}

