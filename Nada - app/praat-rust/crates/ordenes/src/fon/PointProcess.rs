// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/PointProcess.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn infoPeriods(me: &PointProcess, shortestPeriod: f64, longestPeriod: f64, maximumPeriodFactor: f64, precision: i64) {
    let numberOfPeriods = PointProcess_getNumberOfPeriods(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    let meanPeriod = PointProcess_getMeanPeriod(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    let stdevPeriod = PointProcess_getStdevPeriod(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    let jitter_local = PointProcess_getJitter_local(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    let jitter_local_absolute = PointProcess_getJitter_local_absolute(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    let jitter_rap = PointProcess_getJitter_rap(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    let jitter_ppq5 = PointProcess_getJitter_ppq5(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    let jitter_ddp = PointProcess_getJitter_ddp(me, 0.0, 0.0, shortestPeriod, longestPeriod, maximumPeriodFactor);
    MelderInfo_writeLine(&format!("   Number of periods: {}", numberOfPeriods));
    MelderInfo_writeLine(&format!("   Mean period: {} seconds", d(meanPeriod)));
    MelderInfo_writeLine(&format!("   Stdev period: {} seconds", d(stdevPeriod)));
    MelderInfo_writeLine(&format!("   Jitter (local): {}", ftoa::percent(jitter_local, precision)));
    MelderInfo_writeLine(&format!("   Jitter (local, absolute): {} seconds", Melder_fixedExponent(jitter_local_absolute, -6, precision)));
    MelderInfo_writeLine(&format!("   Jitter (rap): {}", ftoa::percent(jitter_rap, precision)));
    MelderInfo_writeLine(&format!("   Jitter (ppq5): {}", ftoa::percent(jitter_ppq5, precision)));
    MelderInfo_writeLine(&format!("   Jitter (ddp): {}", ftoa::percent(jitter_ddp, precision)));
}
// REVISAR: función Function_init
pub fn PointProcess_init(me: &mut PointProcess, tmin: f64, tmax: f64, initialMaxnt: i64) {
    Function_init(me, tmin, tmax);
    me.t.clear();
    me.nt = 0;
}
pub fn PointProcess_create(tmin: f64, tmax: f64, initialMaxnt: i64) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut me = PointProcess::default();
        PointProcess_init(&mut me, tmin, tmax, initialMaxnt);
        Ok(me)
    })().context(|| "PointProcess not created.".into())
}
pub fn PointProcess_createPoissonProcess(startingTime: f64, finishingTime: f64, density: f64) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut me = PointProcess_create(startingTime, finishingTime, 0)?;
        let numberOfPoints = NUMrandomPoisson((finishingTime - startingTime) * density) as i64;
        me.t = randomUniform_VEC(numberOfPoints, startingTime, finishingTime);
        me.nt = numberOfPoints;
        sort_e_VEC_inout(&mut me.t);
        Ok(me)
    })().context(|| "PointProcess (Poisson process) not created.".into())
}
pub fn PointProcess_getLowIndex(me: &PointProcess, t: f64) -> i64 {
    if me.nt == 0 || t < me.t[u(1)] {
        return 0;
    }
    if t >= me.t[u(me.nt)] {
        return me.nt;
    }
    let mut left = 1;
    let mut right = me.nt;
    while left < right - 1 {
        let mid = (left + right) / 2;
        if t >= me.t[u(mid)] {
            left = mid;
        } else {
            right = mid;
        }
    }
    left
}
pub fn PointProcess_getHighIndex(me: &PointProcess, t: f64) -> i64 {
    if me.nt == 0 {
        return 0;
    }
    if t <= me.t[u(1)] {
        return 1;
    }
    if t > me.t[u(me.nt)] {
        return me.nt + 1;
    }
    let mut left = 1;
    let mut right = me.nt;
    while left < right - 1 {
        let mid = (left + right) / 2;
        if t > me.t[u(mid)] {
            left = mid;
        } else {
            right = mid;
        }
    }
    right
}
pub fn PointProcess_getNearestIndex(me: &PointProcess, t: f64) -> i64 {
    if me.nt == 0 {
        return 0;
    }
    if t <= me.t[u(1)] {
        return 1;
    }
    if t >= me.t[u(me.nt)] {
        return me.nt;
    }
    let mut left = 1;
    let mut right = me.nt;
    while left < right - 1 {
        let mid = (left + right) / 2;
        if t >= me.t[u(mid)] {
            left = mid;
        } else {
            right = mid;
        }
    }
    if t - me.t[u(left)] < me.t[u(right)] - t { left } else { right }
}
pub fn PointProcess_addPoint(me: &mut PointProcess, t: f64) -> R<()> {
    (|| -> R<()> {
        if !(isdefined(t)) { return throw("Cannot add a point at an undefined time."); }
        let mut newNumberOfPoints = me.nt + 1;
        me.t.resize(newNumberOfPoints as usize, 0.0);
        if me.nt == 0 || t >= me.t[u(me.nt)] {
            me.nt = newNumberOfPoints;
            me.t[u(newNumberOfPoints)] = t;
        } else {
            let left = PointProcess_getLowIndex(me, t);
            if left == 0 || me.t[u(left)] != t {
                for i in (left + 1..=me.nt).rev() {
                    me.t[u(i + 1)] = me.t[u(i)];
                }
                me.nt = newNumberOfPoints;
                me.t[u(left + 1)] = t;
            }
        }
        Ok(())
    })().context(|| format!("{}: point not added.", messageName(me)))
}
pub fn PointProcess_addPoints(me: &mut PointProcess, times: &[f64]) -> R<()> {
    (|| -> R<()> {
        let mut newNumberOfPoints = me.nt + times.len() as i64;
        me.t.resize(newNumberOfPoints as usize, 0.0);
        asigna(part_mut(&mut me.t, me.nt + 1, newNumberOfPoints), times);
        me.nt = newNumberOfPoints;
        sort_e_VEC_inout(&mut me.t);
        Ok(())
    })().context(|| format!("{}: points not added.", messageName(me)))
}
pub fn PointProcess_removePoint(me: &mut PointProcess, pointNumber: i64) {
    if pointNumber < 1 || pointNumber > me.nt {
        return;
    }
    for i in pointNumber..me.nt {
        me.t[u(i)] = me.t[u(i + 1)];
    }
    let mut newNumberOfPoints = me.nt - 1;
    me.t.resize(newNumberOfPoints as usize, 0.0);
    me.nt = newNumberOfPoints;
}
pub fn PointProcess_removePointNear(me: &mut PointProcess, time: f64) {
    PointProcess_removePoint(me, PointProcess_getNearestIndex(me, time));
}
pub fn PointProcess_removePoints(me: &mut PointProcess, mut first: i64, mut last: i64) {
    Melder_clipLeft(1, &mut first);
    Melder_clipRight(&mut last, me.nt);
    let distance = last - first + 1;
    if distance <= 0 {
        return;
    }
    for i in first + distance..=me.nt {
        me.t[u(i - distance)] = me.t[u(i)];
    }
    let mut newNumberOfPoints = me.nt - distance;
    me.t.resize(newNumberOfPoints as usize, 0.0);
    me.nt = newNumberOfPoints;
}
pub fn PointProcess_removePointsBetween(me: &mut PointProcess, tmin: f64, tmax: f64) {
    PointProcess_removePoints(me, PointProcess_getHighIndex(me, tmin), PointProcess_getLowIndex(me, tmax));
}
pub fn PointProcess_getInterval(me: &PointProcess, t: f64) -> f64 {
    let ileft = PointProcess_getLowIndex(me, t);
    if ileft <= 0 || ileft >= me.nt {
        return undefined;
    }
    me.t[u(ileft + 1)] - me.t[u(ileft)]
}
pub fn PointProcesses_union(me: &PointProcess, thee: &PointProcess) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut him = copia(me);
        if thee.xmin < me.xmin {
            him.xmin = thee.xmin;
        }
        if thee.xmax > me.xmax {
            him.xmax = thee.xmax;
        }
        for i in 1..=thee.nt {
            PointProcess_addPoint(&mut him, thee.t[u(i)])?;
        }
        Ok(him)
    })().context(|| format!("{} & {}: union not computed.", messageName(me), messageName(thee)))
}
pub fn PointProcess_findPoint(me: &PointProcess, t: f64) -> i64 {
    let mut left = 1;
    let mut right = me.nt;
    if me.nt == 0 {
        return 0;
    }
    if t < me.t[u(left)] || t > me.t[u(right)] {
        return 0;
    }
    while left < right - 1 {
        let mid = (left + right) / 2;
        if t == me.t[u(mid)] {
            return mid;
        }
        if t > me.t[u(mid)] {
            left = mid;
        } else {
            right = mid;
        }
    }
    if t == me.t[u(left)] {
        return left;
    }
    if t == me.t[u(right)] {
        return right;
    }
    0
}
pub fn PointProcesses_intersection(me: &PointProcess, thee: &PointProcess) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut him = copia(me);
        if thee.xmin > me.xmin {
            him.xmin = thee.xmin;
        }
        if thee.xmax < me.xmax {
            him.xmax = thee.xmax;
        }
        for i in (1..=me.nt).rev() {
            if !(PointProcess_findPoint(thee, me.t[u(i)]) != 0) {
                PointProcess_removePoint(&mut him, i);
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: intersection not computed.", messageName(me), messageName(thee)))
}
pub fn PointProcesses_difference(me: &PointProcess, thee: &PointProcess) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        let mut him = copia(me);
        for i in (1..=me.nt).rev() {
            if PointProcess_findPoint(thee, me.t[u(i)]) != 0 {
                PointProcess_removePoint(&mut him, i);
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: difference not computed.", messageName(me), messageName(thee)))
}
pub fn PointProcess_fill(me: &mut PointProcess, mut tmin: f64, mut tmax: f64, period: f64) -> R<()> {
    (|| -> R<()> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let n = Melder_ifloor((tmax - tmin) / period)?;
        let mut t = 0.5 * fma(-(n as f64), period, tmin + tmax);
        let mut i = 1;
        while i <= n {
            PointProcess_addPoint(me, t)?;
            i += 1; t += period;
        }
        Ok(())
    })().context(|| format!("{}: not filled.", messageName(me)))
}
pub fn PointProcess_voice(me: &mut PointProcess, period: f64, maxT: f64) -> R<()> {
    (|| -> R<()> {
        let mut ipointright = 0;
        let mut beginVoiceless = me.xmin;
        let mut endVoiceless = 0.0;
        let mut ipointleft = 1;
        while ipointleft <= me.nt {
            endVoiceless = me.t[u(ipointleft)];
            PointProcess_fill(me, beginVoiceless, endVoiceless, period)?;
            ipointright = ipointleft + 1;
            while ipointright <= me.nt {
                if me.t[u(ipointright)] - me.t[u(ipointright - 1)] > maxT {
                    break;
                }
                ipointright += 1;
            }
            ipointright -= 1;
            beginVoiceless = me.t[u(ipointright)] + 0.005;
            ipointleft = ipointright + 1;
        }
        endVoiceless = me.xmax;
        PointProcess_fill(me, beginVoiceless, endVoiceless, period)?;
        Ok(())
    })().context(|| format!("{}: not voiced.", messageName(me)))
}
pub fn PointProcess_getWindowPoints(me: &PointProcess, tmin: f64, tmax: f64) -> MelderIntegerRange {
    MelderIntegerRange { first: PointProcess_getHighIndex(me, tmin), last: PointProcess_getLowIndex(me, tmax) }
}
pub fn PointProcess_isPeriod(me: &PointProcess, ileft: i64, minimumPeriod: f64, maximumPeriod: f64, maximumPeriodFactor: f64) -> bool {
    let iright = ileft + 1;
    if ileft < 1 || iright > me.nt {
        return false;
    }
    if minimumPeriod == maximumPeriod {
        return true;
    }
    let interval = me.t[u(iright)] - me.t[u(ileft)];
    if interval <= 0.0 || interval < minimumPeriod || interval > maximumPeriod {
        return false;
    }
    if isundef(maximumPeriodFactor) || maximumPeriodFactor < 1.0 {
        return true;
    }
    let previousInterval = (if ileft <= 1 { undefined } else { me.t[u(ileft)] - me.t[u(ileft - 1)] });
    let nextInterval = (if iright >= me.nt { undefined } else { me.t[u(iright + 1)] - me.t[u(iright)] });
    let mut previousIntervalFactor = (if isdefined(previousInterval) && previousInterval > 0.0 { interval / previousInterval } else { undefined });
    let mut nextIntervalFactor = (if isdefined(nextInterval) && nextInterval > 0.0 { interval / nextInterval } else { undefined });
    if isundef(previousIntervalFactor) && isundef(nextIntervalFactor) {
        return true;
    }
    if isdefined(previousIntervalFactor) && previousIntervalFactor > 0.0 && previousIntervalFactor < 1.0 {
        previousIntervalFactor = 1.0 / previousIntervalFactor;
    }
    if isdefined(nextIntervalFactor) && nextIntervalFactor > 0.0 && nextIntervalFactor < 1.0 {
        nextIntervalFactor = 1.0 / nextIntervalFactor;
    }
    if isdefined(previousIntervalFactor) && previousIntervalFactor > maximumPeriodFactor && isdefined(nextIntervalFactor) && nextIntervalFactor > maximumPeriodFactor {
        return false;
    }
    true
}
pub fn PointProcess_getNumberOfPeriods(me: &PointProcess, mut tmin: f64, mut tmax: f64, minimumPeriod: f64, maximumPeriod: f64, maximumPeriodFactor: f64) -> i64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    let mut numberOfPeriods = 0;
    for ipoint in pointNumbers.first..pointNumbers.last {
        numberOfPeriods += PointProcess_isPeriod(me, ipoint, minimumPeriod, maximumPeriod, maximumPeriodFactor) as i64;
    }
    numberOfPeriods
}
pub fn PointProcess_getMeanPeriod(me: &PointProcess, mut tmin: f64, mut tmax: f64, minimumPeriod: f64, maximumPeriod: f64, maximumPeriodFactor: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    let mut numberOfPeriods = 0;
    let mut sum = Largo::from(0.0);
    for ipoint in pointNumbers.first..pointNumbers.last {
        if PointProcess_isPeriod(me, ipoint, minimumPeriod, maximumPeriod, maximumPeriodFactor) {
            numberOfPeriods += 1;
            sum += Largo::from(me.t[u(ipoint + 1)] - me.t[u(ipoint)]);
        }
    }
    if numberOfPeriods > 0 { (sum / Largo::entero(numberOfPeriods)).f64() } else { undefined }
}
pub fn PointProcess_getStdevPeriod(me: &PointProcess, mut tmin: f64, mut tmax: f64, minimumPeriod: f64, maximumPeriod: f64, maximumPeriodFactor: f64) -> f64 {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    let mut numberOfPeriods = 0;
    let mut sum = Largo::from(0.0);
    for ipoint in pointNumbers.first..pointNumbers.last {
        if PointProcess_isPeriod(me, ipoint, minimumPeriod, maximumPeriod, maximumPeriodFactor) {
            numberOfPeriods += 1;
            sum += Largo::from(me.t[u(ipoint + 1)] - me.t[u(ipoint)]);
        }
    }
    let minimumNumberOfDatapointsToComputeAStandardDeviation = 2;
    if numberOfPeriods < minimumNumberOfDatapointsToComputeAStandardDeviation {
        return undefined;
    }
    let mean = (sum / Largo::entero(numberOfPeriods)).f64();
    let mut sum2 = Largo::from(0.0);
    for ipoint in pointNumbers.first..pointNumbers.last {
        if PointProcess_isPeriod(me, ipoint, minimumPeriod, maximumPeriod, maximumPeriodFactor) {
            let dperiod = me.t[u(ipoint + 1)] - me.t[u(ipoint)] - mean;
            sum2 += Largo::from(dperiod * dperiod);
        }
    }
    sqrt((sum2 / Largo::entero((numberOfPeriods - 1))).f64())
}
// REVISAR: campo o:MelderCountAndFraction.count
pub fn PointProcess_getCountAndFractionOfVoiceBreaks(me: &PointProcess, tmin: f64, tmax: f64, maximumPeriod: f64) -> MelderCountAndFraction {
    let mut result: MelderCountAndFraction = Default::default();
    let pointNumbers = &PointProcess_getWindowPoints(me, tmin, tmax);
    if pointNumbers.size() > 1 {
        result.denominator = tmax - tmin;
        let mut previousPeriodVoiced = true;
        for ipoint in pointNumbers.first + 1..pointNumbers.last {
            let period = me.t[u(ipoint)] - me.t[u(ipoint - 1)];
            if period > maximumPeriod {
                result.numerator += period;
                if previousPeriodVoiced {
                    result.count += 1;
                    previousPeriodVoiced = false;
                }
            } else {
                previousPeriodVoiced = true;
            }
        }
    }
    result
}

