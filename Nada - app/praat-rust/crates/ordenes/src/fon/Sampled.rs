// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sampled.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función Melder_roundDown; función Melder_roundUp
pub fn Sampled_getWindowSamples(me: &Sampled, xmin: f64, xmax: f64, ixmin: &mut i64, ixmax: &mut i64) -> i64 {
    let ixmin_real = 1.0 + Melder_roundUp((xmin - me.x1) / me.dx);
    let ixmax_real = 1.0 + Melder_roundDown((xmax - me.x1) / me.dx);
    *ixmin = (if ixmin_real < 1.0 { 1 } else { ixmin_real as i64 });
    *ixmax = (if ixmax_real > me.nx as f64 { me.nx } else { ixmax_real as i64 });
    if *ixmin > *ixmax {
        return 0;
    }
    *ixmax - *ixmin + 1
}
pub fn Sampled_shortTermAnalysis(me: &dyn Muestras, windowDuration: f64, timeStep: f64, numberOfFrames: &mut i64, firstTime: &mut f64) -> R<()> {
    let myDuration = me.dx * me.nx as f64;
    if windowDuration > myDuration {
        return throw(format!("{}: shorter than window length.", messageName(me)));
    }
    *numberOfFrames = Melder_ifloor((myDuration - windowDuration) / timeStep)? + 1;
    let ourMidTime = fma(0.5, myDuration, fma(-0.5, me.dx, me.x1));
    let thyDuration = *numberOfFrames as f64 * timeStep;
    *firstTime = fma(0.5, timeStep, fma(-0.5, thyDuration, ourMidTime));
    Ok(())
}
pub fn Sampled_getValueAtSample(me: &dyn Muestras, sampleNumber: i64, levelNumber: i64, unit: i64) -> f64 {
    if sampleNumber < 1 || sampleNumber > me.nx {
        return undefined;
    }
    me.v_getValueAtSample(sampleNumber, levelNumber, unit)
}
pub fn Sampled_listValuesOfAllSamples(me: &dyn Muestras, levelNumber: i64, unit: i64) -> Vec<f64> {
    let mut result = vec![0.0; (me.nx) as usize];
    for isamp in 1..=me.nx {
        result[u(isamp)] = me.v_getValueAtSample(isamp, levelNumber, unit);
    }
    result
}
pub fn Sampled_listValuesAtXes(me: &dyn Muestras, xes: &[f64], levelNumber: i64, unit: i64, interpolate: bool) -> R<Vec<f64>> {
    let mut result = vec![0.0; (xes.len() as i64) as usize];
    for ix in 1..=xes.len() as i64 {
        result[u(ix)] = Sampled_getValueAtX(me, xes[u(ix)], levelNumber, unit, interpolate)?;
    }
    Ok(result)
}
pub fn Sampled_getValueAtX(me: &dyn Muestras, x: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    if x < me.xmin || x > me.xmax {
        return Ok(undefined);
    }
    if interpolate {
        let index_real = Sampled_xToIndex(me, x);
        let leftIndex = Melder_ifloor(index_real)?;
        let mut nearIndex = 0;
        let mut farIndex = 0;
        let mut phase = index_real - leftIndex as f64;
        if phase < 0.5 {
            nearIndex = leftIndex;
            farIndex = leftIndex + 1;
        } else {
            farIndex = leftIndex;
            nearIndex = leftIndex + 1;
            phase = 1.0 - phase;
        }
        if nearIndex < 1 || nearIndex > me.nx {
            return Ok(undefined);
        }
        let nearValue = me.v_getValueAtSample(nearIndex, levelNumber, unit);
        if isundef(nearValue) {
            return Ok(undefined);
        }
        if farIndex < 1 || farIndex > me.nx {
            return Ok(nearValue);
        }
        let farValue = me.v_getValueAtSample(farIndex, levelNumber, unit);
        if isundef(farValue) {
            return Ok(nearValue);
        }
        return Ok(fma(phase, (farValue - nearValue), nearValue));
    }
    Ok(Sampled_getValueAtSample(me, Sampled_xToNearestIndex(me, x)?, levelNumber, unit))
}
pub fn autoWindowDomainSamples(me: &Sampled, inout_xmin: &mut f64, inout_xmax: &mut f64, out_imin: &mut i64, out_imax: &mut i64) -> i64 {
    Function_unidirectionalAutowindow(me, inout_xmin, inout_xmax);
    if !Function_intersectRangeWithDomain(me, inout_xmin, inout_xmax) {
        return 0;
    }
    Sampled_getWindowSamples(me, *inout_xmin, *inout_xmax, out_imin, out_imax)
}
pub fn Sampled_countDefinedSamples(me: &dyn Muestras, mut xmin: f64, mut xmax: f64, levelNumber: i64, unit: i64) -> i64 {
    let mut imin = 0;
    let mut imax = 0;
    let numberOfFrames = autoWindowDomainSamples(me, &mut xmin, &mut xmax, &mut imin, &mut imax);
    if numberOfFrames < 1 {
        return 0;
    }
    let mut numberOfDefinedSamples = 0;
    for isamp in imin..=imax {
        let value = me.v_getValueAtSample(isamp, levelNumber, unit);
        if isdefined(value) {
            numberOfDefinedSamples += 1;
        }
    }
    numberOfDefinedSamples
}
// REVISAR: función sort_e_VEC_inout; instrucción: esperaba ] y hay: value ) ) definedValues [ ++ definedSampleNumber ] = value ; } Melder_assert (; nombre ++
pub fn Sampled_getSortedValues(me: &dyn Muestras, mut xmin: f64, mut xmax: f64, levelNumber: i64, unit: i64) -> Vec<f64> {
    let numberOfDefinedSamples = Sampled_countDefinedSamples(me, xmin, xmax, levelNumber, unit);
    if numberOfDefinedSamples == 0 {
        return Default::default();
    }
    let mut definedValues = vec![0.0; (numberOfDefinedSamples) as usize];
    let mut imin = 0;
    let mut imax = 0;
    autoWindowDomainSamples(me, &mut xmin, &mut xmax, &mut imin, &mut imax);
    let mut definedSampleNumber = 0;
    for isamp in imin..=imax {
        let value = me.v_getValueAtSample(isamp, levelNumber, unit);
        if isdefined(value) {
            definedSampleNumber += 1;
            definedValues[u(definedSampleNumber)] = value;
        }
    }
    sort_e_VEC_inout(&mut definedValues);
    definedValues
}
pub fn Sampled_getQuantile(me: &dyn Muestras, xmin: f64, xmax: f64, quantile: f64, levelNumber: i64, unit: i64) -> R<f64> {
    (|| -> R<f64> {
        let values = Sampled_getSortedValues(me, xmin, xmax, levelNumber, unit);
        Ok(NUMquantile(&values, quantile))
    })().context(|| format!("{}: quantile not computed.", messageName(me)))
}
pub fn getSumAndDefinitionRange(me: &dyn Muestras, mut xmin: f64, mut xmax: f64, levelNumber: i64, unit: i64, interpolate: bool, mut out_sum: Option<&mut f64>, mut out_definitionRange: Option<&mut f64>) -> R<()> {
    let mut sum = Largo::from(0.0);
    let mut definitionRange = Largo::from(0.0);
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if Function_intersectRangeWithDomain(me, &mut xmin, &mut xmax) {
        if interpolate {
            let mut imin = 0;
            let mut imax = 0;
            if Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax) > 0 {
                let leftEdge = fma(-0.5, me.dx, me.x1);
                let rightEdge = fma(me.nx as f64, me.dx, leftEdge);
                for isamp in imin..=imax {
                    let mut value = me.v_getValueAtSample(isamp, levelNumber, unit);
                    if isdefined(value) {
                        definitionRange += Largo::from(1.0);
                        sum += Largo::from(value);
                    }
                }
                if xmin > leftEdge {
                    let mut phase = (fma((imin - 1) as f64, me.dx, me.x1) - xmin) / me.dx;
                    let mut rightValue = Sampled_getValueAtSample(me, imin, levelNumber, unit);
                    let mut leftValue = Sampled_getValueAtSample(me, imin - 1, levelNumber, unit);
                    if isdefined(rightValue) {
                        definitionRange -= Largo::from(0.5);
                        sum -= Largo::from(0.5 * rightValue);
                        if isdefined(leftValue) {
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * fma(0.5 * phase, (leftValue - rightValue), rightValue));
                        } else {
                            if phase > 0.5 {
                                phase = 0.5;
                            }
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * rightValue);
                        }
                    } else if isdefined(leftValue) && phase > 0.5 {
                        definitionRange += Largo::from(phase - 0.5);
                        sum += Largo::from((phase - 0.5) * leftValue);
                    }
                }
                if xmax < rightEdge {
                    let mut phase = (xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                    let mut leftValue = Sampled_getValueAtSample(me, imax, levelNumber, unit);
                    let mut rightValue = Sampled_getValueAtSample(me, imax + 1, levelNumber, unit);
                    if isdefined(leftValue) {
                        definitionRange -= Largo::from(0.5);
                        sum -= Largo::from(0.5 * leftValue);
                        if isdefined(rightValue) {
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * fma(0.5 * phase, (rightValue - leftValue), leftValue));
                        } else {
                            if phase > 0.5 {
                                phase = 0.5;
                            }
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * leftValue);
                        }
                    } else if isdefined(rightValue) && phase > 0.5 {
                        definitionRange += Largo::from(phase - 0.5);
                        sum += Largo::from((phase - 0.5) * rightValue);
                    }
                }
            } else {
                let leftValue = Sampled_getValueAtSample(me, imax, levelNumber, unit);
                let rightValue = Sampled_getValueAtSample(me, imin, levelNumber, unit);
                let mut phase1 = (xmin - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                let mut phase2 = (xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                if imin == imax + 1 {
                    if isdefined(leftValue) {
                        if isdefined(rightValue) {
                            definitionRange += Largo::from(phase2 - phase1);
                            sum += Largo::from((phase2 - phase1) * fma(0.5 * (phase1 + phase2), (rightValue - leftValue), leftValue));
                        } else if phase1 < 0.5 {
                            if phase2 > 0.5 {
                                phase2 = 0.5;
                            }
                            definitionRange += Largo::from(phase2 - phase1);
                            sum += Largo::from((phase2 - phase1) * leftValue);
                        }
                    } else if isdefined(rightValue) && phase2 > 0.5 {
                        if phase1 < 0.5 {
                            phase1 = 0.5;
                        }
                        definitionRange += Largo::from(phase2 - phase1);
                        sum += Largo::from((phase2 - phase1) * rightValue);
                    }
                }
            }
        } else {
            let rimin = Sampled_xToIndex(me, xmin);
            let rimax = Sampled_xToIndex(me, xmax);
            if rimax >= 0.5 && rimin < me.nx as f64 + 0.5 {
                let imin = (if rimin < 0.5 { 0 } else { Melder_iround(rimin)? });
                let imax = (if rimax >= me.nx as f64 + 0.5 { me.nx + 1 } else { Melder_iround(rimax)? });
                for isamp in imin + 1..imax {
                    let mut value = me.v_getValueAtSample(isamp, levelNumber, unit);
                    if isdefined(value) {
                        definitionRange += Largo::from(1.0);
                        sum += Largo::from(value);
                    }
                }
                if imin == imax {
                    let mut value = me.v_getValueAtSample(imin, levelNumber, unit);
                    if isdefined(value) {
                        let mut phase = rimax - rimin;
                        definitionRange += Largo::from(phase);
                        sum += Largo::from(phase * value);
                    }
                } else {
                    if imin >= 1 {
                        let mut value = me.v_getValueAtSample(imin, levelNumber, unit);
                        if isdefined(value) {
                            let mut phase = imin as f64 - rimin + 0.5;
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * value);
                        }
                    }
                    if imax <= me.nx {
                        let value = me.v_getValueAtSample(imax, levelNumber, unit);
                        if isdefined(value) {
                            let phase = rimax - imax as f64 + 0.5;
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * value);
                        }
                    }
                }
            }
        }
    }
    if let Some(out_sum) = out_sum.as_deref_mut() {
        *out_sum = sum.f64();
    }
    if let Some(out_definitionRange) = out_definitionRange.as_deref_mut() {
        *out_definitionRange = definitionRange.f64();
    }
    Ok(())
}
pub fn getSumOfSquaredAndDefinitionRange(me: &dyn Muestras, mut xmin: f64, mut xmax: f64, levelNumber: i64, unit: i64, mean: f64, interpolate: bool, mut out_sumOfSquared: Option<&mut f64>, mut out_definitionRange: Option<&mut f64>) -> R<()> {
    let mut sumOfSquared = Largo::from(0.0);
    let mut definitionRange = Largo::from(0.0);
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if Function_intersectRangeWithDomain(me, &mut xmin, &mut xmax) {
        if interpolate {
            let mut imin = 0;
            let mut imax = 0;
            if Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax) > 0 {
                let leftEdge = fma(-0.5, me.dx, me.x1);
                let rightEdge = fma(me.nx as f64, me.dx, leftEdge);
                for isamp in imin..=imax {
                    let mut value = me.v_getValueAtSample(isamp, levelNumber, unit);
                    if isdefined(value) {
                        value -= mean;
                        value *= value;
                        definitionRange += Largo::from(1.0);
                        sumOfSquared += Largo::from(value);
                    }
                }
                if xmin > leftEdge {
                    let mut phase = (fma((imin - 1) as f64, me.dx, me.x1) - xmin) / me.dx;
                    let mut rightValue = Sampled_getValueAtSample(me, imin, levelNumber, unit);
                    let mut leftValue = Sampled_getValueAtSample(me, imin - 1, levelNumber, unit);
                    if isdefined(rightValue) {
                        rightValue -= mean;
                        rightValue *= rightValue;
                        definitionRange -= Largo::from(0.5);
                        sumOfSquared -= Largo::from(0.5 * rightValue);
                        if isdefined(leftValue) {
                            leftValue -= mean;
                            leftValue *= leftValue;
                            definitionRange += Largo::from(phase);
                            sumOfSquared += Largo::from(phase * fma(0.5 * phase, (leftValue - rightValue), rightValue));
                        } else {
                            if phase > 0.5 {
                                phase = 0.5;
                            }
                            definitionRange += Largo::from(phase);
                            sumOfSquared += Largo::from(phase * rightValue);
                        }
                    } else if isdefined(leftValue) && phase > 0.5 {
                        leftValue -= mean;
                        leftValue *= leftValue;
                        definitionRange += Largo::from(phase - 0.5);
                        sumOfSquared += Largo::from((phase - 0.5) * leftValue);
                    }
                }
                if xmax < rightEdge {
                    let mut phase = (xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                    let mut leftValue = Sampled_getValueAtSample(me, imax, levelNumber, unit);
                    let mut rightValue = Sampled_getValueAtSample(me, imax + 1, levelNumber, unit);
                    if isdefined(leftValue) {
                        leftValue -= mean;
                        leftValue *= leftValue;
                        definitionRange -= Largo::from(0.5);
                        sumOfSquared -= Largo::from(0.5 * leftValue);
                        if isdefined(rightValue) {
                            rightValue -= mean;
                            rightValue *= rightValue;
                            definitionRange += Largo::from(phase);
                            sumOfSquared += Largo::from(phase * fma(0.5 * phase, (rightValue - leftValue), leftValue));
                        } else {
                            if phase > 0.5 {
                                phase = 0.5;
                            }
                            definitionRange += Largo::from(phase);
                            sumOfSquared += Largo::from(phase * leftValue);
                        }
                    } else if isdefined(rightValue) && phase > 0.5 {
                        rightValue -= mean;
                        rightValue *= rightValue;
                        definitionRange += Largo::from(phase - 0.5);
                        sumOfSquared += Largo::from((phase - 0.5) * rightValue);
                    }
                }
            } else {
                let mut leftValue = Sampled_getValueAtSample(me, imax, levelNumber, unit);
                let mut rightValue = Sampled_getValueAtSample(me, imin, levelNumber, unit);
                let mut phase1 = (xmin - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                let mut phase2 = (xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                if imin == imax + 1 {
                    if isdefined(leftValue) {
                        leftValue -= mean;
                        leftValue *= leftValue;
                        if isdefined(rightValue) {
                            rightValue -= mean;
                            rightValue *= rightValue;
                            definitionRange += Largo::from(phase2 - phase1);
                            sumOfSquared += Largo::from((phase2 - phase1) * fma(0.5 * (phase1 + phase2), (rightValue - leftValue), leftValue));
                        } else if phase1 < 0.5 {
                            if phase2 > 0.5 {
                                phase2 = 0.5;
                            }
                            definitionRange += Largo::from(phase2 - phase1);
                            sumOfSquared += Largo::from((phase2 - phase1) * leftValue);
                        }
                    } else if isdefined(rightValue) && phase2 > 0.5 {
                        rightValue -= mean;
                        rightValue *= rightValue;
                        if phase1 < 0.5 {
                            phase1 = 0.5;
                        }
                        definitionRange += Largo::from(phase2 - phase1);
                        sumOfSquared += Largo::from((phase2 - phase1) * rightValue);
                    }
                }
            }
        } else {
            let rimin = Sampled_xToIndex(me, xmin);
            let rimax = Sampled_xToIndex(me, xmax);
            if rimax >= 0.5 && rimin < me.nx as f64 + 0.5 {
                let imin = if rimin < 0.5 { 0 } else { Melder_iround(rimin)? };
                let imax = if rimax >= me.nx as f64 + 0.5 { me.nx + 1 } else { Melder_iround(rimax)? };
                for isamp in imin + 1..imax {
                    let mut value = me.v_getValueAtSample(isamp, levelNumber, unit);
                    if isdefined(value) {
                        value -= mean;
                        value *= value;
                        definitionRange += Largo::from(1.0);
                        sumOfSquared += Largo::from(value);
                    }
                }
                if imin == imax {
                    let mut value = me.v_getValueAtSample(imin, levelNumber, unit);
                    if isdefined(value) {
                        let mut phase = rimax - rimin;
                        value -= mean;
                        value *= value;
                        definitionRange += Largo::from(phase);
                        sumOfSquared += Largo::from(phase * value);
                    }
                } else {
                    if imin >= 1 {
                        let mut value = me.v_getValueAtSample(imin, levelNumber, unit);
                        if isdefined(value) {
                            let mut phase = imin as f64 - rimin + 0.5;
                            value -= mean;
                            value *= value;
                            definitionRange += Largo::from(phase);
                            sumOfSquared += Largo::from(phase * value);
                        }
                    }
                    if imax <= me.nx {
                        let mut value = me.v_getValueAtSample(imax, levelNumber, unit);
                        if isdefined(value) {
                            let phase = rimax - imax as f64 + 0.5;
                            value -= mean;
                            value *= value;
                            definitionRange += Largo::from(phase);
                            sumOfSquared += Largo::from(phase * value);
                        }
                    }
                }
            }
        }
    }
    if let Some(out_sumOfSquared) = out_sumOfSquared.as_deref_mut() {
        *out_sumOfSquared = sumOfSquared.f64();
    }
    if let Some(out_definitionRange) = out_definitionRange.as_deref_mut() {
        *out_definitionRange = definitionRange.f64();
    }
    Ok(())
}
pub fn Sampled_getMean(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut sum = 0.0;
    let mut definitionRange = 0.0;
    getSumAndDefinitionRange(me, xmin, xmax, levelNumber, unit, interpolate, Some(&mut sum), Some(&mut definitionRange))?;
    Ok(if definitionRange <= 0.0 { undefined } else { sum / definitionRange })
}
pub fn Sampled_getMeanOfSquared(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut sumOfSquared = 0.0;
    let mut definitionRange = 0.0;
    getSumOfSquaredAndDefinitionRange(me, xmin, xmax, levelNumber, unit, 0.0, interpolate, Some(&mut sumOfSquared), Some(&mut definitionRange))?;
    Ok(if definitionRange <= 0.0 { undefined } else { sumOfSquared / definitionRange })
}
pub fn Sampled_getMean_standardUnit(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, averagingUnit: i64, interpolate: bool) -> R<f64> {
    let mean = Sampled_getMean(me, xmin, xmax, levelNumber, averagingUnit, interpolate)?;
    Ok(Function_convertSpecialToStandardUnit(me, mean, levelNumber, averagingUnit))
}
pub fn Sampled_getMeanOfSquared_standardUnit(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, averagingUnit: i64, interpolate: bool) -> R<f64> {
    let meanOfSquared = Sampled_getMeanOfSquared(me, xmin, xmax, levelNumber, averagingUnit, interpolate)?;
    Ok(Function_convertSpecialToStandardUnit(me, meanOfSquared, levelNumber, averagingUnit))
}
pub fn Sampled_getIntegral(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut sum = 0.0;
    let mut definitionRange = 0.0;
    getSumAndDefinitionRange(me, xmin, xmax, levelNumber, unit, interpolate, Some(&mut sum), Some(&mut definitionRange))?;
    Ok(sum * me.dx)
}
pub fn Sampled_getIntegralOfSquared(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut sumOfSquared = 0.0;
    let mut definitionRange = 0.0;
    getSumOfSquaredAndDefinitionRange(me, xmin, xmax, levelNumber, unit, 0.0, interpolate, Some(&mut sumOfSquared), Some(&mut definitionRange))?;
    Ok(sumOfSquared * me.dx)
}
pub fn Sampled_getIntegral_standardUnit(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, averagingUnit: i64, interpolate: bool) -> R<f64> {
    let integral = Sampled_getIntegral(me, xmin, xmax, levelNumber, averagingUnit, interpolate)?;
    Ok(Function_convertSpecialToStandardUnit(me, integral, levelNumber, averagingUnit))
}
pub fn Sampled_getIntegralOfSquared_standardUnit(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, averagingUnit: i64, interpolate: bool) -> R<f64> {
    let integral = Sampled_getIntegral(me, xmin, xmax, levelNumber, averagingUnit, interpolate)?;
    Ok(Function_convertSpecialToStandardUnit(me, integral, levelNumber, averagingUnit))
}
pub fn Sampled_getStandardDeviation(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut sum = 0.0;
    let mut sumOfSquared = 0.0;
    let mut definitionRange = 0.0;
    getSumAndDefinitionRange(me, xmin, xmax, levelNumber, unit, interpolate, Some(&mut sum), Some(&mut definitionRange))?;
    if definitionRange < 2.0 {
        return Ok(undefined);
    }
    getSumOfSquaredAndDefinitionRange(me, xmin, xmax, levelNumber, unit, sum / definitionRange, interpolate, Some(&mut sumOfSquared), Some(&mut definitionRange))?;
    Ok(sqrt(sumOfSquared / (definitionRange - 1.0)))
}
pub fn Sampled_getStandardDeviation_standardUnit(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, averagingUnit: i64, interpolate: bool) -> R<f64> {
    let stdev = Sampled_getStandardDeviation(me, xmin, xmax, levelNumber, averagingUnit, interpolate)?;
    Ok(Function_convertSpecialToStandardUnit(me, stdev, levelNumber, averagingUnit))
}
// REVISAR: función ARRAY_TO_VEC; instrucción: esperaba ; y hay: = xOfMinimum = undefined ; end : if ( return_minimum ) * return_minimum =; instrucción: esperaba ; y hay: = xOfMinimum = undefined ; goto end ; } Function_unidirectionalAutowindow ( me , &; instrucción: esperaba ; y hay: = xOfMinimum = undefined ; goto end ; } integer imin , imax ;; instrucción: esperaba ] y hay: { const double y [ ] = { fleft , fmid , fright }; nombre ]; nombre end; nombre goto; nombre y
pub fn Sampled_getMinimumAndX(me: &dyn Muestras, mut xmin: f64, mut xmax: f64, levelNumber: i64, unit: i64, interpolate: bool, mut return_minimum: Option<&mut f64>, mut return_xOfMinimum: Option<&mut f64>) -> R<()> {
    let mut minimum = 1e301;
    let mut xOfMinimum = 0.0;
    if isundef(xmin) || isundef(xmax) {
        if let Some(r) = return_minimum.as_deref_mut() { *r = undefined; }
        if let Some(r) = return_xOfMinimum.as_deref_mut() { *r = undefined; }
        return Ok(());
    }
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if !Function_intersectRangeWithDomain(me, &mut xmin, &mut xmax) {
        if let Some(r) = return_minimum.as_deref_mut() { *r = undefined; }
        if let Some(r) = return_xOfMinimum.as_deref_mut() { *r = undefined; }
        return Ok(());
    }
    let mut imin = 0;
    let mut imax = 0;
    if !(Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax) != 0) {
        let mut fleft = Sampled_getValueAtX(me, xmin, levelNumber, unit, interpolate)?;
        let mut fright = Sampled_getValueAtX(me, xmax, levelNumber, unit, interpolate)?;
        if isdefined(fleft) && fleft < minimum {
            minimum = fleft;
            xOfMinimum = xmin;
        }
        if isdefined(fright) && fright < minimum {
            minimum = fright;
            xOfMinimum = xmax;
        }
    } else {
        for i in imin..=imax {
            let fmid = me.v_getValueAtSample(i, levelNumber, unit);
            if isundef(fmid) {
                continue;
            }
            if !interpolate {
                if fmid < minimum {
                    minimum = fmid;
                    xOfMinimum = i as f64;
                }
            } else {
                let mut fleft = (if i <= 1 { undefined } else { me.v_getValueAtSample(i - 1, levelNumber, unit) });
                let mut fright = (if i >= me.nx { undefined } else { me.v_getValueAtSample(i + 1, levelNumber, unit) });
                if isundef(fleft) || isundef(fright) {
                    if fmid < minimum {
                        minimum = fmid;
                        xOfMinimum = i as f64;
                    }
                } else if fmid < fleft && fmid <= fright {
                    let y = [fleft, fmid, fright];
                    let mut i_real = 0.0;
                    let localMinimum = NUMimproveMinimum(&y, 2, NUM_PEAK_INTERPOLATE_PARABOLIC, &mut i_real);
                    if localMinimum < minimum {
                        minimum = localMinimum;
                        xOfMinimum = i_real + i as f64 - 2.0;
                    }
                }
            }
        }
        xOfMinimum = fma((xOfMinimum - 1.0), me.dx, me.x1);
        if interpolate {
            let fleft = Sampled_getValueAtX(me, xmin, levelNumber, unit, true)?;
            let fright = Sampled_getValueAtX(me, xmax, levelNumber, unit, true)?;
            if isdefined(fleft) && fleft < minimum {
                minimum = fleft;
                xOfMinimum = xmin;
            }
            if isdefined(fright) && fright < minimum {
                minimum = fright;
                xOfMinimum = xmax;
            }
        }
        Melder_clip(xmin, &mut xOfMinimum, xmax);
    }
    if minimum == 1e301 {
        xOfMinimum = undefined;
        minimum = xOfMinimum;
    }
    if let Some(r) = return_minimum.as_deref_mut() { *r = minimum; }
    if let Some(return_xOfMinimum) = return_xOfMinimum.as_deref_mut() {
        *return_xOfMinimum = xOfMinimum;
    }
    Ok(())
}
pub fn Sampled_getMinimum(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut minimum = 0.0;
    Sampled_getMinimumAndX(me, xmin, xmax, levelNumber, unit, interpolate, Some(&mut minimum), None)?;
    Ok(minimum)
}
pub fn Sampled_getXOfMinimum(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut time = 0.0;
    Sampled_getMinimumAndX(me, xmin, xmax, levelNumber, unit, interpolate, None, Some(&mut time))?;
    Ok(time)
}
// REVISAR: función ARRAY_TO_VEC; instrucción: esperaba ; y hay: = xOfMaximum = undefined ; end : if ( return_maximum ) * return_maximum =; instrucción: esperaba ; y hay: = xOfMaximum = undefined ; goto end ; } Function_unidirectionalAutowindow ( me , &; instrucción: esperaba ; y hay: = xOfMaximum = undefined ; goto end ; } integer imin , imax ;; instrucción: esperaba ] y hay: { const double y [ ] = { fleft , fmid , fright }; nombre ]; nombre end; nombre goto; nombre y
pub fn Sampled_getMaximumAndX(me: &dyn Muestras, mut xmin: f64, mut xmax: f64, levelNumber: i64, unit: i64, interpolate: bool, mut return_maximum: Option<&mut f64>, mut return_xOfMaximum: Option<&mut f64>) -> R<()> {
    let mut maximum = -1e301;
    let mut xOfMaximum = 0.0;
    if isundef(xmin) || isundef(xmax) {
        if let Some(r) = return_maximum.as_deref_mut() { *r = undefined; }
        if let Some(r) = return_xOfMaximum.as_deref_mut() { *r = undefined; }
        return Ok(());
    }
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if !Function_intersectRangeWithDomain(me, &mut xmin, &mut xmax) {
        if let Some(r) = return_maximum.as_deref_mut() { *r = undefined; }
        if let Some(r) = return_xOfMaximum.as_deref_mut() { *r = undefined; }
        return Ok(());
    }
    let mut imin = 0;
    let mut imax = 0;
    if !(Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax) != 0) {
        let mut fleft = Sampled_getValueAtX(me, xmin, levelNumber, unit, interpolate)?;
        let mut fright = Sampled_getValueAtX(me, xmax, levelNumber, unit, interpolate)?;
        if isdefined(fleft) && fleft > maximum {
            maximum = fleft;
            xOfMaximum = xmin;
        }
        if isdefined(fright) && fright > maximum {
            maximum = fright;
            xOfMaximum = xmax;
        }
    } else {
        for i in imin..=imax {
            let fmid = me.v_getValueAtSample(i, levelNumber, unit);
            if isundef(fmid) {
                continue;
            }
            if !interpolate {
                if fmid > maximum {
                    maximum = fmid;
                    xOfMaximum = i as f64;
                }
            } else {
                let mut fleft = (if i <= 1 { undefined } else { me.v_getValueAtSample(i - 1, levelNumber, unit) });
                let mut fright = (if i >= me.nx { undefined } else { me.v_getValueAtSample(i + 1, levelNumber, unit) });
                if isundef(fleft) || isundef(fright) {
                    if fmid > maximum {
                        maximum = fmid;
                        xOfMaximum = i as f64;
                    }
                } else if fmid > fleft && fmid >= fright {
                    let y = [fleft, fmid, fright];
                    let mut i_real = 0.0;
                    let localMaximum = NUMimproveMaximum(&y, 2, NUM_PEAK_INTERPOLATE_PARABOLIC, &mut i_real);
                    if localMaximum > maximum {
                        maximum = localMaximum;
                        xOfMaximum = i_real + i as f64 - 2.0;
                    }
                }
            }
        }
        xOfMaximum = fma((xOfMaximum - 1.0), me.dx, me.x1);
        if interpolate {
            let fleft = Sampled_getValueAtX(me, xmin, levelNumber, unit, true)?;
            let fright = Sampled_getValueAtX(me, xmax, levelNumber, unit, true)?;
            if isdefined(fleft) && fleft > maximum {
                maximum = fleft;
                xOfMaximum = xmin;
            }
            if isdefined(fright) && fright > maximum {
                maximum = fright;
                xOfMaximum = xmax;
            }
        }
        Melder_clip(xmin, &mut xOfMaximum, xmax);
    }
    if maximum == -1e301 {
        xOfMaximum = undefined;
        maximum = xOfMaximum;
    }
    if let Some(r) = return_maximum.as_deref_mut() { *r = maximum; }
    if let Some(return_xOfMaximum) = return_xOfMaximum.as_deref_mut() {
        *return_xOfMaximum = xOfMaximum;
    }
    Ok(())
}
pub fn Sampled_getMaximum(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut maximum = 0.0;
    Sampled_getMaximumAndX(me, xmin, xmax, levelNumber, unit, interpolate, Some(&mut maximum), None)?;
    Ok(maximum)
}
pub fn Sampled_getXOfMaximum(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut time = 0.0;
    Sampled_getMaximumAndX(me, xmin, xmax, levelNumber, unit, interpolate, None, Some(&mut time))?;
    Ok(time)
}

