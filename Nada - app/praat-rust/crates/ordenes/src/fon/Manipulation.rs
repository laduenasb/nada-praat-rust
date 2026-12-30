// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Manipulation.cpp (Paul Boersma), sin los dibujos.
use super::*;
/// Máximo intervalo entre dos pulsos sonoros.
const MAX_T: f64 = 0.02000000001;
pub fn Manipulation_create(tmin: f64, tmax: f64) -> R<Manipulation> {
    (|| -> R<Manipulation> {
        let mut me = Manipulation::default();
        me.xmin = tmin;
        me.xmax = tmax;
        me.duration = Some(Box::new(DurationTier_create(tmin, tmax)?));
        Ok(me)
    })().context(|| "Manipulation object not created.".into())
}
pub fn Manipulation_replaceOriginalSound(me: &mut Manipulation, sound: &Sound) -> R<()> {
    (|| -> R<()> {
        me.sound = Some(Box::new(Sound_convertToMono(sound)?));
        Vector_subtractMean(me.sound.as_mut().unwrap());
        me.lpc = Some(Box::new(LPC::default()));
        Ok(())
    })().context(|| format!("{}: original Sound not replaced with {}.", messageName(me), messageName(sound)))
}
pub fn Manipulation_replacePulses(me: &mut Manipulation, pulses: &PointProcess) -> R<()> {
    (|| -> R<()> {
        me.pulses = Some(Box::new(copia(pulses)));
        Ok(())
    })().context(|| format!("{}: pulses not replaced with {}.", messageName(me), messageName(pulses)))
}
pub fn Manipulation_replacePitchTier(me: &mut Manipulation, pitch: &PitchTier) -> R<()> {
    (|| -> R<()> {
        me.pitch = Some(Box::new(copia(pitch)));
        Ok(())
    })().context(|| format!("{}: pitch tier not replaced with {}.", messageName(me), messageName(pitch)))
}
pub fn Manipulation_replaceDurationTier(me: &mut Manipulation, duration: &DurationTier) -> R<()> {
    (|| -> R<()> {
        me.duration = Some(Box::new(copia(duration)));
        Ok(())
    })().context(|| format!("{}: duration tier not replaced with {}.", messageName(me), messageName(duration)))
}
pub fn Sound_to_Manipulation(me: &Sound, timeStep: f64, pitchFloor: f64, pitchCeiling: f64) -> R<Manipulation> {
    (|| -> R<Manipulation> {
        let mut thee = Manipulation_create(me.xmin, me.xmax)?;
        thee.sound = Some(Box::new(Sound_convertToMono(me)?));
        Vector_subtractMean(thee.sound.as_mut().unwrap());
        let pitch = Sound_to_Pitch(thee.sound.as_ref().unwrap(), timeStep, pitchFloor, pitchCeiling)?;
        thee.pulses = Some(Box::new(Sound_Pitch_to_PointProcess_cc(thee.sound.as_mut().unwrap(), &pitch)?));
        thee.pitch = Some(Box::new(Pitch_to_PitchTier(&pitch)?));
        Ok(thee)
    })().context(|| format!("{}: not converted to Manipulation.", messageName(me)))
}
pub fn Sound_Pitch_to_Manipulation(sound: &Sound, pitch: &Pitch) -> R<Manipulation> {
    (|| -> R<Manipulation> {
        let mut me = Manipulation_create(sound.xmin, sound.xmax)?;
        me.sound = Some(Box::new(Sound_convertToMono(sound)?));
        Vector_subtractMean(me.sound.as_mut().unwrap());
        me.pulses = Some(Box::new(Sound_Pitch_to_PointProcess_cc(me.sound.as_mut().unwrap(), pitch)?));
        me.pitch = Some(Box::new(Pitch_to_PitchTier(pitch)?));
        Ok(me)
    })().context(|| format!("{} & {}: not converted to Manipulation.", messageName(sound), messageName(pitch)))
}
// REVISAR: nombre MAX_T
pub fn Sound_PointProcess_to_Manipulation(sound: &Sound, point: &PointProcess) -> R<Manipulation> {
    (|| -> R<Manipulation> {
        let mut me = Manipulation_create(sound.xmin, sound.xmax)?;
        me.sound = Some(Box::new(Sound_convertToMono(sound)?));
        Vector_subtractMean(me.sound.as_mut().unwrap());
        me.pulses = Some(Box::new(copia(point)));
        me.pitch = Some(Box::new(PointProcess_to_PitchTier(point, MAX_T)?));
        Ok(me)
    })().context(|| format!("{} & {}: not converted to Manipulation.", messageName(sound), messageName(point)))
}
pub fn PointProcess_getFirstVoicedPoint(me: &PointProcess, maxT: f64) -> i64 {
    for i in 1..me.nt {
        if me.t[u(i + 1)] - me.t[u(i)] <= maxT {
            return i;
        }
    }
    0
}
pub fn copyRise(me: &Sound, tmin: f64, tmax: f64, thee: &mut Sound, tmaxTarget: f64) -> R<()> {
    let mut imin = Sampled_xToHighIndex(me, tmin)?;
    if imin < 1 {
        imin = 1;
    }
    let mut imax = Sampled_xToHighIndex(me, tmax)? - 1;
    if imax > me.nx {
        imax = me.nx;
    }
    if imax < imin {
        return Ok(());
    }
    let imaxTarget = Sampled_xToHighIndex(thee, tmaxTarget)? - 1;
    let distance = imaxTarget - imax;
    let dphase = NUMpi / (imax - imin + 1) as f64;
    for i in imin..=imax {
        let iTarget = i + distance;
        if iTarget >= 1 && iTarget <= thee.nx {
            thee.z[p(1, iTarget)] = fma(me.z[p(1, i)] * 0.5, (1.0 - cos(dphase * ((i - imin) as f64 + 0.5))), thee.z[p(1, iTarget)]);
        }
    }
    Ok(())
}
pub fn copyFall(me: &Sound, tmin: f64, tmax: f64, thee: &mut Sound, tminTarget: f64) -> R<()> {
    let mut imin = Sampled_xToHighIndex(me, tmin)?;
    if imin < 1 {
        imin = 1;
    }
    let mut imax = Sampled_xToHighIndex(me, tmax)? - 1;
    if imax > me.nx {
        imax = me.nx;
    }
    if imax < imin {
        return Ok(());
    }
    let iminTarget = Sampled_xToHighIndex(thee, tminTarget)?;
    let distance = iminTarget - imin;
    let dphase = NUMpi / (imax - imin + 1) as f64;
    for i in imin..=imax {
        let iTarget = i + distance;
        if iTarget >= 1 && iTarget <= thee.nx {
            thee.z[p(1, iTarget)] = fma(me.z[p(1, i)] * 0.5, (1.0 + cos(dphase * ((i - imin) as f64 + 0.5))), thee.z[p(1, iTarget)]);
        }
    }
    Ok(())
}
pub fn copyBell(me: &Sound, tmid: f64, leftWidth: f64, rightWidth: f64, thee: &mut Sound, tmidTarget: f64) -> R<()> {
    copyRise(me, tmid - leftWidth, tmid, thee, tmidTarget)?;
    copyFall(me, tmid, tmid + rightWidth, thee, tmidTarget)?;
    Ok(())
}
pub fn copyBell2(me: &Sound, source: &PointProcess, isource: i64, mut leftWidth: f64, mut rightWidth: f64, thee: &mut Sound, tmidTarget: f64, maxT: f64) -> R<()> {
    let tmid = source.t[u(isource)];
    if isource > 1 && tmid - source.t[u(isource - 1)] <= maxT {
        let sourceLeftWidth = tmid - source.t[u(isource - 1)];
        if sourceLeftWidth < leftWidth {
            leftWidth = sourceLeftWidth;
        }
    }
    if isource < source.nt && source.t[u(isource + 1)] - tmid <= maxT {
        let sourceRightWidth = source.t[u(isource + 1)] - tmid;
        if sourceRightWidth < rightWidth {
            rightWidth = sourceRightWidth;
        }
    }
    copyBell(me, tmid, leftWidth, rightWidth, thee, tmidTarget)?;
    Ok(())
}
pub fn copyFlat(me: &Sound, tmin: f64, tmax: f64, thee: &mut Sound, tminTarget: f64) -> R<()> {
    let mut imin = Sampled_xToHighIndex(me, tmin)?;
    if imin < 1 {
        imin = 1;
    }
    let mut imax = Sampled_xToHighIndex(me, tmax)? - 1;
    if imax > me.nx {
        imax = me.nx;
    }
    if imax < imin {
        return Ok(());
    }
    let mut iminTarget = Sampled_xToHighIndex(thee, tminTarget)?;
    if iminTarget < 1 {
        iminTarget = 1;
    }
    let imaxTarget = iminTarget + (imax - imin);
    asigna(part_mut(thee.z.row_mut(1 as usize), iminTarget, imaxTarget), part(&me.z.row(1 as usize), imin, imax));
    Ok(())
}
pub fn Sound_Point_Point_to_Sound(me: &Sound, source: &PointProcess, target: &PointProcess, maxT: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_create(1, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        if source.nt < 2 || target.nt < 2 {
            thee.z = me.z.clone();
            return Ok(thee);
        }
        for i in 1..=target.nt {
            let tmid = target.t[u(i)];
            let tleft = if i > 1 { target.t[u(i - 1)] } else { me.xmin };
            let tright = if i < target.nt { target.t[u(i + 1)] } else { me.xmax };
            let mut leftWidth = tmid - tleft;
            let mut rightWidth = tright - tmid;
            let leftVoiced = (i > 1 && leftWidth <= maxT) as i64;
            let rightVoiced = (i < target.nt && rightWidth <= maxT) as i64;
            let isource = PointProcess_getNearestIndex(source, tmid);
            if !(leftVoiced != 0) {
                leftWidth = rightWidth;
            }
            if !(rightVoiced != 0) {
                rightWidth = leftWidth;
            }
            if leftVoiced != 0 || rightVoiced != 0 {
                copyBell2(me, source, isource, leftWidth, rightWidth, &mut thee, tmid, maxT)?;
                if !(leftVoiced != 0) {
                    let mut startOfFlat = (if i == 1 { tleft } else { (tleft + tmid) / 2.0 });
                    let mut endOfFlat = tmid - leftWidth;
                    copyFlat(me, startOfFlat, endOfFlat, &mut thee, startOfFlat)?;
                    copyFall(me, endOfFlat, tmid, &mut thee, endOfFlat)?;
                } else if !(rightVoiced != 0) {
                    let mut startOfFlat = tmid + rightWidth;
                    let mut endOfFlat = (if i == target.nt { tright } else { (tmid + tright) / 2.0 });
                    copyRise(me, tmid, startOfFlat, &mut thee, startOfFlat)?;
                    copyFlat(me, startOfFlat, endOfFlat, &mut thee, startOfFlat)?;
                }
            } else {
                let startOfFlat = (if i == 1 { tleft } else { (tleft + tmid) / 2.0 });
                let endOfFlat = (if i == target.nt { tright } else { (tmid + tright) / 2.0 });
                copyFlat(me, startOfFlat, endOfFlat, &mut thee, startOfFlat)?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not manipulated.", messageName(me)))
}
pub fn Sound_Point_Pitch_Duration_to_Sound(me: &Sound, pulses: &PointProcess, pitch: &PitchTier, duration: &DurationTier, maxT: f64) -> R<Sound> {
    (|| -> R<Sound> {
        let mut ipointleft = 0;
        let mut ipointright = 0;
        let mut deltat = 0.0;
        let mut handledTime = me.xmin;
        let mut startOfSourceNoise = 0.0;
        let mut endOfSourceNoise = 0.0;
        let mut startOfTargetNoise = 0.0;
        let mut endOfTargetNoise = 0.0;
        let mut durationOfSourceNoise = 0.0;
        let mut durationOfTargetNoise = 0.0;
        let mut startOfSourceVoice = 0.0;
        let mut endOfSourceVoice = 0.0;
        let mut startOfTargetVoice = 0.0;
        let mut endOfTargetVoice = 0.0;
        let mut durationOfSourceVoice = 0.0;
        let mut durationOfTargetVoice = 0.0;
        let mut startingPeriod = 0.0;
        let mut finishingPeriod = 0.0;
        let mut ttarget = 0.0;
        let mut voicelessPeriod = 0.0;
        if duration.points.at.len() as i64 == 0 {
            return throw("No duration points.");
        }
        let mut thee = Sound_create(1, me.xmin, fma(3.0, (me.xmax - me.xmin), me.xmin), 3 * me.nx, me.dx, me.x1)?;
        if true && pitch.points.at.len() as i64 != 0 {
            ipointleft = 1;
            while ipointleft <= pulses.nt {
                startOfSourceVoice = pulses.t[u(ipointleft)];
                startingPeriod = 1.0 / RealTier_getValueAtTime(pitch, startOfSourceVoice);
                startOfSourceVoice = fma(-0.5, startingPeriod, startOfSourceVoice);
                startOfSourceNoise = handledTime;
                endOfSourceNoise = startOfSourceVoice;
                durationOfSourceNoise = endOfSourceNoise - startOfSourceNoise;
                startOfTargetNoise = startOfSourceNoise + deltat;
                endOfTargetNoise = startOfTargetNoise + RealTier_getArea(duration, startOfSourceNoise, endOfSourceNoise);
                durationOfTargetNoise = endOfTargetNoise - startOfTargetNoise;
                voicelessPeriod = NUMrandomUniform(0.008, 0.012);
                ttarget = fma(0.5, voicelessPeriod, startOfTargetNoise);
                while ttarget < endOfTargetNoise {
                    let mut tleft = startOfSourceNoise;
                    let mut tright = endOfSourceNoise;
                    for i in 1..=15 {
                        let mut tsourcemid = 0.5 * (tleft + tright);
                        let mut ttargetmid = startOfTargetNoise + RealTier_getArea(duration, startOfSourceNoise, tsourcemid);
                        if ttargetmid < ttarget {
                            tleft = tsourcemid;
                        } else {
                            tright = tsourcemid;
                        }
                    }
                    let mut tsource = 0.5 * (tleft + tright);
                    copyBell(me, tsource, voicelessPeriod, voicelessPeriod, &mut thee, ttarget)?;
                    voicelessPeriod = NUMrandomUniform(0.008, 0.012);
                    ttarget += voicelessPeriod;
                }
                deltat += durationOfTargetNoise - durationOfSourceNoise;
                ipointright = ipointleft + 1;
                while ipointright <= pulses.nt {
                    if pulses.t[u(ipointright)] - pulses.t[u(ipointright - 1)] > maxT {
                        break;
                    }
                    ipointright += 1;
                }
                ipointright -= 1;
                endOfSourceVoice = pulses.t[u(ipointright)];
                let finishingPitch = RealTier_getValueAtTime(pitch, endOfSourceVoice);
                if finishingPitch == 0.0 {
                    for ipoint in 1..=pitch.points.at.len() as i64 { Melder_casual(&format!("Pitch point {ipoint} is RealPoint Hz")) }
                    Melder_casual(&format!("ipointleft = {ipointleft}"));
                    return throw("Unexpected zero pitch value.");
                }
                finishingPeriod = 1.0 / finishingPitch;
                endOfSourceVoice = fma(0.5, finishingPeriod, endOfSourceVoice);
                durationOfSourceVoice = endOfSourceVoice - startOfSourceVoice;
                startOfTargetVoice = startOfSourceVoice + deltat;
                endOfTargetVoice = startOfTargetVoice + RealTier_getArea(duration, startOfSourceVoice, endOfSourceVoice);
                durationOfTargetVoice = endOfTargetVoice - startOfTargetVoice;
                ttarget = fma(0.5, startingPeriod, startOfTargetVoice);
                while ttarget < endOfTargetVoice {
                    let mut tleft = startOfSourceVoice;
                    let mut tright = endOfSourceVoice;
                    for i in 1..=15 {
                        let mut tsourcemid = 0.5 * (tleft + tright);
                        let mut ttargetmid = startOfTargetVoice + RealTier_getArea(duration, startOfSourceVoice, tsourcemid);
                        if ttargetmid < ttarget {
                            tleft = tsourcemid;
                        } else {
                            tright = tsourcemid;
                        }
                    }
                    let mut tsource = 0.5 * (tleft + tright);
                    let period = 1.0 / RealTier_getValueAtTime(pitch, tsource);
                    let isourcepulse = PointProcess_getNearestIndex(pulses, tsource);
                    copyBell2(me, pulses, isourcepulse, period, period, &mut thee, ttarget, maxT)?;
                    ttarget += period;
                }
                deltat += durationOfTargetVoice - durationOfSourceVoice;
                handledTime = endOfSourceVoice;
                ipointleft = ipointright + 1;
            }
        }
        startOfSourceNoise = handledTime;
        endOfSourceNoise = me.xmax;
        durationOfSourceNoise = endOfSourceNoise - startOfSourceNoise;
        startOfTargetNoise = startOfSourceNoise + deltat;
        endOfTargetNoise = startOfTargetNoise + RealTier_getArea(duration, startOfSourceNoise, endOfSourceNoise);
        durationOfTargetNoise = endOfTargetNoise - startOfTargetNoise;
        voicelessPeriod = NUMrandomUniform(0.008, 0.012);
        ttarget = fma(0.5, voicelessPeriod, startOfTargetNoise);
        while ttarget < endOfTargetNoise {
            let mut tleft = startOfSourceNoise;
            let mut tright = endOfSourceNoise;
            for i in 1..=15 {
                let tsourcemid = 0.5 * (tleft + tright);
                let ttargetmid = startOfTargetNoise + RealTier_getArea(duration, startOfSourceNoise, tsourcemid);
                if ttargetmid < ttarget {
                    tleft = tsourcemid;
                } else {
                    tright = tsourcemid;
                }
            }
            let tsource = 0.5 * (tleft + tright);
            copyBell(me, tsource, voicelessPeriod, voicelessPeriod, &mut thee, ttarget)?;
            voicelessPeriod = NUMrandomUniform(0.008, 0.012);
            ttarget += voicelessPeriod;
        }
        thee.xmax = thee.xmin + RealTier_getArea(duration, me.xmin, me.xmax);
        if fabs(thee.xmax - me.xmax) < 1e-12 {
            thee.xmax = me.xmax;
        }
        thee.nx = Sampled_xToLowIndex(&thee, thee.xmax)?;
        if thee.nx > 3 * me.nx {
            thee.nx = 3 * me.nx;
        }
        let nx = thee.nx as usize; thee.z.cells.truncate(nx);
        thee.z.ncol = thee.nx as usize;
        Ok(thee)
    })().context(|| format!("{}: not manipulated.", messageName(me)))
}
// REVISAR: nombre MAX_T
pub fn synthesize_overlapAdd_nodur(me: &Manipulation) -> R<Sound> {
    (|| -> R<Sound> {
        if me.sound.is_none() {
            return throw("Missing original sound.");
        }
        if me.pulses.is_none() {
            return throw("Missing pulses analysis.");
        }
        if me.pitch.is_none() {
            return throw("Missing pitch manipulation.");
        }
        let targetPulses = PitchTier_Point_to_PointProcess(me.pitch.as_ref().unwrap(), me.pulses.as_ref().unwrap(), MAX_T)?;
        Ok(Sound_Point_Point_to_Sound(me.sound.as_ref().unwrap(), me.pulses.as_ref().unwrap(), &targetPulses, MAX_T)?)
    })().context(|| format!("{}: overlap-add synthesis (without duration) not performed.", messageName(me)))
}
// REVISAR: nombre MAX_T
pub fn synthesize_overlapAdd(me: &Manipulation) -> R<Sound> {
    if me.duration.is_none() || me.duration.as_ref().unwrap().points.at.len() as i64 == 0 {
        return Ok(synthesize_overlapAdd_nodur(me)?);
    }
    (|| -> R<Sound> {
        if me.sound.is_none() {
            return throw("Missing original sound.");
        }
        if me.pulses.is_none() {
            return throw("Missing pulses analysis.");
        }
        if me.pitch.is_none() {
            return throw("Missing pitch manipulation.");
        }
        Ok(Sound_Point_Pitch_Duration_to_Sound(me.sound.as_ref().unwrap(), me.pulses.as_ref().unwrap(), me.pitch.as_ref().unwrap(), me.duration.as_ref().unwrap(), MAX_T)?)
    })().context(|| format!("{}: overlap-add synthesis not performed.", messageName(me)))
}
pub fn synthesize_pulses(me: &Manipulation) -> R<Sound> {
    (|| -> R<Sound> {
        if me.pulses.is_none() {
            return throw("Missing pulses analysis.");
        }
        Ok(PointProcess_to_Sound_pulseTrain(me.pulses.as_ref().unwrap(), 44100.0, 0.7, 0.05, 30)?)
    })().context(|| format!("{}: pulses synthesis not performed.", messageName(me)))
}
pub fn synthesize_pitch(me: &Manipulation) -> R<Sound> {
    (|| -> R<Sound> {
        if me.pitch.is_none() {
            return throw("Missing pitch tier.");
        }
        let pulses = PitchTier_to_PointProcess(me.pitch.as_ref().unwrap())?;
        Ok(PointProcess_to_Sound_pulseTrain(&pulses, 44100.0, 0.7, 0.05, 30)?)
    })().context(|| format!("{}: pitch manipulation not synthesized.", messageName(me)))
}
// REVISAR: nombre MAX_T
pub fn synthesize_pulses_pitch(me: &Manipulation) -> R<Sound> {
    (|| -> R<Sound> {
        if me.pulses.is_none() {
            return throw("Missing pulses analysis.");
        }
        if me.pitch.is_none() {
            return throw("Missing pitch tier.");
        }
        let pulses = PitchTier_Point_to_PointProcess(me.pitch.as_ref().unwrap(), me.pulses.as_ref().unwrap(), MAX_T)?;
        Ok(PointProcess_to_Sound_pulseTrain(&pulses, 44100.0, 0.7, 0.05, 30)?)
    })().context(|| format!("{}: pitch pulses manipulation not synthesized.", messageName(me)))
}
// REVISAR: nombre MAX_T
pub fn Sound_PointProcess_fillVoiceless(me: &mut Sound, pulses: &PointProcess) -> R<()> {
    let mut ipointleft = 0;
    let mut ipointright = 0;
    let mut beginVoiceless = me.xmin;
    let mut endVoiceless = 0.0;
    ipointleft = 1;
    while ipointleft <= pulses.nt {
        let mut i1 = 0;
        let mut i2 = 0;
        let mut i = 0;
        endVoiceless = pulses.t[u(ipointleft)] - 0.005;
        i1 = Sampled_xToHighIndex(me, beginVoiceless)?;
        if i1 < 1 {
            i1 = 1;
        }
        if i1 > me.nx {
            i1 = me.nx;
        }
        i2 = Sampled_xToLowIndex(me, endVoiceless)?;
        if i2 < 1 {
            i2 = 1;
        }
        if i2 > me.nx {
            i2 = me.nx;
        }
        if i2 - i1 > 10 {
            i = i1;
            while i <= i2 {
                me.z[p(1, i)] = NUMrandomGauss(0.0, 0.3);
                i += 1;
            }
        }
        ipointright = ipointleft + 1;
        while ipointright <= pulses.nt {
            if pulses.t[u(ipointright)] - pulses.t[u(ipointright - 1)] > MAX_T {
                break;
            }
            ipointright += 1;
        }
        ipointright -= 1;
        beginVoiceless = pulses.t[u(ipointright)] + 0.005;
        ipointleft = ipointright + 1;
    }
    endVoiceless = me.xmax;
    {
        let mut i1 = 0;
        let mut i2 = 0;
        let mut i = 0;
        i1 = Sampled_xToHighIndex(me, beginVoiceless)?;
        if i1 < 1 {
            i1 = 1;
        }
        if i1 > me.nx {
            i1 = me.nx;
        }
        i2 = Sampled_xToLowIndex(me, endVoiceless)?;
        if i2 < 1 {
            i2 = 1;
        }
        if i2 > me.nx {
            i2 = me.nx;
        }
        if i2 - i1 > 10 {
            i = i1;
            while i <= i2 {
                me.z[p(1, i)] = NUMrandomGauss(0.0, 0.3);
                i += 1;
            }
        }
    }
    Ok(())
}
pub fn synthesize_pulses_lpc(me: &mut Manipulation) -> R<Sound> {
    (|| -> R<Sound> {
        if me.lpc.is_none() {
            if me.sound.is_none() {
                return throw("Missing original sound.");
            }
            let sound10k = Sound_resample(me.sound.as_mut().unwrap(), 10000.0, 50)?;
            me.lpc = Some(Box::new(alg::Sound_to_LPC_burg(&sound10k, 20, 0.025, 0.01, 50.0)?));
        }
        if me.pulses.is_none() {
            return throw("Missing pulses analysis.");
        }
        let mut train = PointProcess_to_Sound_pulseTrain(me.pulses.as_ref().unwrap(), 1.0 / me.lpc.as_ref().unwrap().samplingPeriod, 0.7, 0.05, 30)?;
        train.dx = me.lpc.as_ref().unwrap().samplingPeriod;
        Sound_PointProcess_fillVoiceless(&mut train, me.pulses.as_ref().unwrap())?;
        let mut result = alg::LPC_Sound_filter(me.lpc.as_ref().unwrap(), &train, true)?;
        let dx = result.dx; VECdeemphasize_f_inplace(result.z.row_mut(1 as usize), dx, 50.0);
        Vector_scale(&mut result, 0.99)?;
        Ok(result)
    })().context(|| format!("{}: LPC synthesis not performed.", messageName(me)))
}
// REVISAR: nombre MAX_T
pub fn synthesize_pitch_lpc(me: &mut Manipulation) -> R<Sound> {
    (|| -> R<Sound> {
        if me.lpc.is_none() {
            if me.sound.is_none() {
                return throw("Missing original sound.");
            }
            let sound10k = Sound_resample(me.sound.as_mut().unwrap(), 10000.0, 50)?;
            me.lpc = Some(Box::new(alg::Sound_to_LPC_burg(&sound10k, 20, 0.025, 0.01, 50.0)?));
        }
        if me.pitch.is_none() {
            return throw("Missing pitch manipulation.");
        }
        if me.pulses.is_none() {
            return throw("Missing pulses analysis.");
        }
        let pulses = PitchTier_Point_to_PointProcess(me.pitch.as_ref().unwrap(), me.pulses.as_ref().unwrap(), MAX_T)?;
        let mut train = PointProcess_to_Sound_pulseTrain(&pulses, 1.0 / me.lpc.as_ref().unwrap().samplingPeriod, 0.7, 0.05, 30)?;
        train.dx = me.lpc.as_ref().unwrap().samplingPeriod;
        Sound_PointProcess_fillVoiceless(&mut train, me.pulses.as_ref().unwrap())?;
        let mut result = alg::LPC_Sound_filter(me.lpc.as_ref().unwrap(), &train, true)?;
        let dx = result.dx; VECdeemphasize_f_inplace(result.z.row_mut(1 as usize), dx, 50.0);
        Vector_scale(&mut result, 0.99)?;
        Ok(result)
    })().context(|| format!("{}: pitch LPC synthesis not performed.", messageName(me)))
}
// REVISAR: nombre Manipulation_OVERLAPADD; nombre Manipulation_OVERLAPADD_NODUR; nombre Manipulation_PITCH; nombre Manipulation_PITCH_HUM; nombre Manipulation_PITCH_LPC; nombre Manipulation_PITCH_LPC_INTENSITY; nombre Manipulation_PULSES; nombre Manipulation_PULSES_FORMANT; nombre Manipulation_PULSES_FORMANT_INTENSITY; nombre Manipulation_PULSES_HUM; nombre Manipulation_PULSES_LPC; nombre Manipulation_PULSES_LPC_INTENSITY; nombre Manipulation_PULSES_PITCH; nombre Manipulation_PULSES_PITCH_HUM
pub fn Manipulation_to_Sound(me: &mut Manipulation, method: i64) -> R<Sound> {
    match method {
        Manipulation_OVERLAPADD => {
            return Ok(synthesize_overlapAdd(me)?);
        }
        Manipulation_PULSES => {
            return Ok(synthesize_pulses(me)?);
        }
        Manipulation_PULSES_HUM => {
            return Ok(synthesize_pulses_hum(me)?);
        }
        Manipulation_PITCH => {
            return Ok(synthesize_pitch(me)?);
        }
        Manipulation_PITCH_HUM => {
            return Ok(synthesize_pitch_hum(me)?);
        }
        Manipulation_PULSES_PITCH => {
            return Ok(synthesize_pulses_pitch(me)?);
        }
        Manipulation_PULSES_PITCH_HUM => {
            return Ok(synthesize_pulses_pitch_hum(me)?);
        }
        Manipulation_OVERLAPADD_NODUR => {
            return Ok(synthesize_overlapAdd_nodur(me)?);
        }
        Manipulation_PULSES_FORMANT => {
            return nulo();
        }
        Manipulation_PULSES_FORMANT_INTENSITY => {
            return nulo();
        }
        Manipulation_PULSES_LPC => {
            return Ok(synthesize_pulses_lpc(me)?);
        }
        Manipulation_PULSES_LPC_INTENSITY => {
            return nulo();
        }
        Manipulation_PITCH_LPC => {
            return Ok(synthesize_pitch_lpc(me)?);
        }
        Manipulation_PITCH_LPC_INTENSITY => {
            return nulo();
        }
        _ => {
            return Ok(synthesize_overlapAdd(me)?);
        }
    }
}
pub fn Manipulation_AnyTier_to_Manipulation(me: &Manipulation, tier: &dyn PorTiempo) -> R<Manipulation> {
    (|| -> R<Manipulation> {
        if me.pitch.is_none() {
            return throw("Missing pitch manipulation.");
        }
        let mut result = copia(me);
        result.pitch = Some(Box::new(PitchTier_AnyTier_to_PitchTier(me.pitch.as_ref().unwrap(), tier)?));
        Ok(result)
    })().context(|| format!("{}: not converted.", messageName(me)))
}

pub fn synthesize_pulses_hum(me: &Manipulation) -> R<Sound> {
    (|| -> R<Sound> { let Some(pulses) = &me.pulses else { return throw("Missing pulses analysis.") }; PointProcess_to_Sound_hum(pulses) })().context(|| format!("{}: pulses hum synthesis not performed.", messageName(me)))
}
pub fn synthesize_pitch_hum(me: &Manipulation) -> R<Sound> {
    (|| -> R<Sound> { let Some(pitch) = &me.pitch else { return throw("Missing pitch tier.") }; PointProcess_to_Sound_hum(&PitchTier_to_PointProcess(pitch)?) })().context(|| format!("{}: pitch hum manipulation not synthesized.", messageName(me)))
}
pub fn synthesize_pulses_pitch_hum(me: &Manipulation) -> R<Sound> {
    (|| -> R<Sound> {
        let Some(pulses) = &me.pulses else { return throw("Missing pulses analysis.") };
        let Some(pitch) = &me.pitch else { return throw("Missing pitch tier.") };
        PointProcess_to_Sound_hum(&PitchTier_Point_to_PointProcess(pitch, pulses, MAX_T)?)
    })().context(|| format!("{}: pitch pulses hum manipulation not synthesized.", messageName(me)))
}
