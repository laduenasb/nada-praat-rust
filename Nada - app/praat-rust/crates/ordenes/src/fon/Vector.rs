// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Vector.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn kVector_valueInterpolation_to_interpolationDepth(valueInterpolationType: kVector_valueInterpolation) -> i64 {
    match valueInterpolationType {
        kVector_valueInterpolation::UNDEFINED => {
            return NUM_VALUE_INTERPOLATE_LINEAR;
        }
        kVector_valueInterpolation::NEAREST => {
            return NUM_VALUE_INTERPOLATE_NEAREST;
        }
        kVector_valueInterpolation::LINEAR => {
            return NUM_VALUE_INTERPOLATE_LINEAR;
        }
        kVector_valueInterpolation::CUBIC => {
            return NUM_VALUE_INTERPOLATE_CUBIC;
        }
        kVector_valueInterpolation::SINC70 => {
            return NUM_VALUE_INTERPOLATE_SINC70;
        }
        kVector_valueInterpolation::SINC700 => {
            return NUM_VALUE_INTERPOLATE_SINC700;
        }
        _ => {}
    }
    0
}
pub fn kVector_peakInterpolation_to_interpolationDepth(peakInterpolationType: kVector_peakInterpolation) -> i64 {
    match peakInterpolationType {
        kVector_peakInterpolation::UNDEFINED => {
            return NUM_PEAK_INTERPOLATE_PARABOLIC;
        }
        kVector_peakInterpolation::NONE => {
            return NUM_PEAK_INTERPOLATE_NONE;
        }
        kVector_peakInterpolation::PARABOLIC => {
            return NUM_PEAK_INTERPOLATE_PARABOLIC;
        }
        kVector_peakInterpolation::CUBIC => {
            return NUM_PEAK_INTERPOLATE_CUBIC;
        }
        kVector_peakInterpolation::SINC70 => {
            return NUM_PEAK_INTERPOLATE_SINC70;
        }
        kVector_peakInterpolation::SINC700 => {
            return NUM_PEAK_INTERPOLATE_SINC700;
        }
        _ => {}
    }
    0
}
pub fn Vector_getValueAtX(me: &Vector, x: f64, ilevel: i64, valueInterpolationType: kVector_valueInterpolation) -> f64 {
    let leftEdge = fma(-0.5, me.dx, me.x1);
    let rightEdge = fma(me.nx as f64, me.dx, leftEdge);
    if x < leftEdge || x > rightEdge {
        return undefined;
    }
    let interpolationDepth = kVector_valueInterpolation_to_interpolationDepth(valueInterpolationType);
    if ilevel > Vector_CHANNEL_AVERAGE {
        let mut index_real = (x - me.x1) / me.dx + 1.0;
        return NUM_interpolate_sinc(me.z.row(ilevel as usize), index_real, interpolationDepth);
    }
    let mut sum = Largo::from(0.0);
    for ichan in 1..=me.ny {
        let index_real = (x - me.x1) / me.dx + 1.0;
        sum += Largo::from(NUM_interpolate_sinc(me.z.row(ichan as usize), index_real, interpolationDepth));
    }
    (sum / Largo::entero(me.ny)).f64()
}
pub fn Vector_getMinimumAndX(me: &Vector, mut xmin: f64, mut xmax: f64, channelNumber: i64, peakInterpolationType: kVector_peakInterpolation, mut out_minimum: Option<&mut f64>, mut out_xOfMinimum: Option<&mut f64>) {
    let y = me.z.row(channelNumber as usize);
    let mut minimum = 0.0;
    let mut x = 0.0;
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut imin = 0;
    let mut imax = 0;
    if !(Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax) != 0) {
        let valueInterpolationType = (if peakInterpolationType > kVector_peakInterpolation::NONE { kVector_valueInterpolation::LINEAR } else { kVector_valueInterpolation::NEAREST });
        let yleft = Vector_getValueAtX(me, xmin, channelNumber, valueInterpolationType);
        let yright = Vector_getValueAtX(me, xmax, channelNumber, valueInterpolationType);
        minimum = min(yleft, yright);
        x = (if yleft == yright { (xmin + xmax) / 2.0 } else { if yleft < yright { xmin } else { xmax } });
    } else {
        minimum = y[u(imin)];
        x = imin as f64;
        if y[u(imax)] < minimum {
            minimum = y[u(imax)];
            x = imax as f64;
        }
        if imin == 1 {
            imin += 1;
        }
        if imax == me.nx {
            imax -= 1;
        }
        for i in imin..=imax {
            if y[u(i)] < y[u(i - 1)] && y[u(i)] <= y[u(i + 1)] {
                let mut i_real = 0.0;
                let localMinimum = NUMimproveMinimum(y, i, kVector_peakInterpolation_to_interpolationDepth(peakInterpolationType), &mut i_real);
                if localMinimum < minimum {
                    minimum = localMinimum;
                    x = i_real;
                }
            }
        }
        x = fma((x - 1.0), me.dx, me.x1);
        Melder_clip(xmin, &mut x, xmax);
    }
    if let Some(out_minimum) = out_minimum.as_deref_mut() {
        *out_minimum = minimum;
    }
    if let Some(out_xOfMinimum) = out_xOfMinimum.as_deref_mut() {
        *out_xOfMinimum = x;
    }
}
pub fn Vector_getMinimumAndXAndChannel(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation, mut out_minimum: Option<&mut f64>, mut out_xOfMinimum: Option<&mut f64>, mut out_channelOfMinimum: Option<&mut i64>) {
    let mut minimum = 0.0;
    let mut xOfMinimum = 0.0;
    let mut channelOfMinimum = 1;
    Vector_getMinimumAndX(me, xmin, xmax, 1, peakInterpolationType, Some(&mut minimum), Some(&mut xOfMinimum));
    for channel in 2..=me.ny {
        let mut minimumOfChannel = 0.0;
        let mut xOfMinimumOfChannel = 0.0;
        Vector_getMinimumAndX(me, xmin, xmax, channel, peakInterpolationType, Some(&mut minimumOfChannel), Some(&mut xOfMinimumOfChannel));
        if minimumOfChannel < minimum {
            minimum = minimumOfChannel;
            xOfMinimum = xOfMinimumOfChannel;
            channelOfMinimum = channel;
        }
    }
    if let Some(out_minimum) = out_minimum.as_deref_mut() {
        *out_minimum = minimum;
    }
    if let Some(out_xOfMinimum) = out_xOfMinimum.as_deref_mut() {
        *out_xOfMinimum = xOfMinimum;
    }
    if let Some(out_channelOfMinimum) = out_channelOfMinimum.as_deref_mut() {
        *out_channelOfMinimum = channelOfMinimum;
    }
}
pub fn Vector_getMinimum(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation) -> f64 {
    let mut minimum = 0.0;
    Vector_getMinimumAndXAndChannel(me, xmin, xmax, peakInterpolationType, Some(&mut minimum), None, None);
    minimum
}
pub fn Vector_getXOfMinimum(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation) -> f64 {
    let mut xOfMinimum = 0.0;
    Vector_getMinimumAndXAndChannel(me, xmin, xmax, peakInterpolationType, None, Some(&mut xOfMinimum), None);
    xOfMinimum
}
pub fn Vector_getChannelOfMinimum(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation) -> i64 {
    let mut channelOfMinimum = 0;
    Vector_getMinimumAndXAndChannel(me, xmin, xmax, peakInterpolationType, None, None, Some(&mut channelOfMinimum));
    channelOfMinimum
}
pub fn Vector_getMaximumAndX(me: &Vector, mut xmin: f64, mut xmax: f64, channelNumber: i64, peakInterpolationType: kVector_peakInterpolation, mut out_maximum: Option<&mut f64>, mut out_xOfMaximum: Option<&mut f64>) {
    let y = me.z.row(channelNumber as usize);
    let mut maximum = 0.0;
    let mut x = 0.0;
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut imin = 0;
    let mut imax = 0;
    let mut i = 0;
    if !(Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax) != 0) {
        let valueInterpolationType = (if peakInterpolationType > kVector_peakInterpolation::NONE { kVector_valueInterpolation::LINEAR } else { kVector_valueInterpolation::NEAREST });
        let yleft = Vector_getValueAtX(me, xmin, channelNumber, valueInterpolationType);
        let yright = Vector_getValueAtX(me, xmax, channelNumber, valueInterpolationType);
        maximum = max(yleft, yright);
        x = (if yleft == yright { (xmin + xmax) / 2.0 } else { if yleft > yright { xmin } else { xmax } });
    } else {
        maximum = y[u(imin)];
        x = imin as f64;
        if y[u(imax)] > maximum {
            maximum = y[u(imax)];
            x = imax as f64;
        }
        if imin == 1 {
            imin += 1;
        }
        if imax == me.nx {
            imax -= 1;
        }
        i = imin;
        while i <= imax {
            if y[u(i)] > y[u(i - 1)] && y[u(i)] >= y[u(i + 1)] {
                let mut i_real = 0.0;
                let localMaximum = NUMimproveMaximum(y, i, kVector_peakInterpolation_to_interpolationDepth(peakInterpolationType), &mut i_real);
                if localMaximum > maximum {
                    maximum = localMaximum;
                    x = i_real;
                }
            }
            i += 1;
        }
        x = fma((x - 1.0), me.dx, me.x1);
        Melder_clip(xmin, &mut x, xmax);
    }
    if let Some(out_maximum) = out_maximum.as_deref_mut() {
        *out_maximum = maximum;
    }
    if let Some(out_xOfMaximum) = out_xOfMaximum.as_deref_mut() {
        *out_xOfMaximum = x;
    }
}
pub fn Vector_getMaximumAndXAndChannel(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation, mut out_maximum: Option<&mut f64>, mut out_xOfMaximum: Option<&mut f64>, mut out_channelOfMaximum: Option<&mut i64>) {
    let mut maximum = 0.0;
    let mut xOfMaximum = 0.0;
    let mut channelOfMaximum = 1;
    Vector_getMaximumAndX(me, xmin, xmax, 1, peakInterpolationType, Some(&mut maximum), Some(&mut xOfMaximum));
    for channel in 2..=me.ny {
        let mut maximumOfChannel = 0.0;
        let mut xOfMaximumOfChannel = 0.0;
        Vector_getMaximumAndX(me, xmin, xmax, channel, peakInterpolationType, Some(&mut maximumOfChannel), Some(&mut xOfMaximumOfChannel));
        if maximumOfChannel > maximum {
            maximum = maximumOfChannel;
            xOfMaximum = xOfMaximumOfChannel;
            channelOfMaximum = channel;
        }
    }
    if let Some(out_maximum) = out_maximum.as_deref_mut() {
        *out_maximum = maximum;
    }
    if let Some(out_xOfMaximum) = out_xOfMaximum.as_deref_mut() {
        *out_xOfMaximum = xOfMaximum;
    }
    if let Some(out_channelOfMaximum) = out_channelOfMaximum.as_deref_mut() {
        *out_channelOfMaximum = channelOfMaximum;
    }
}
pub fn Vector_getMaximum(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation) -> f64 {
    let mut maximum = 0.0;
    Vector_getMaximumAndXAndChannel(me, xmin, xmax, peakInterpolationType, Some(&mut maximum), None, None);
    maximum
}
pub fn Vector_getXOfMaximum(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation) -> f64 {
    let mut xOfMaximum = 0.0;
    Vector_getMaximumAndXAndChannel(me, xmin, xmax, peakInterpolationType, None, Some(&mut xOfMaximum), None);
    xOfMaximum
}
pub fn Vector_getChannelOfMaximum(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation) -> i64 {
    let mut channelOfMaximum = 0;
    Vector_getMaximumAndXAndChannel(me, xmin, xmax, peakInterpolationType, None, None, Some(&mut channelOfMaximum));
    channelOfMaximum
}
pub fn Vector_getAbsoluteExtremum(me: &Vector, xmin: f64, xmax: f64, peakInterpolationType: kVector_peakInterpolation) -> f64 {
    let minimum = Vector_getMinimum(me, xmin, xmax, peakInterpolationType);
    let maximum = Vector_getMaximum(me, xmin, xmax, peakInterpolationType);
    max(fabs(minimum), fabs(maximum))
}
pub fn Vector_getMean(me: &Vector, xmin: f64, xmax: f64, channel: i64) -> R<f64> {
    Ok(Sampled_getMean(me, xmin, xmax, channel, 0, true)?)
}
pub fn Vector_getStandardDeviation(me: &Vector, mut xmin: f64, mut xmax: f64, ilevel: i64) -> R<f64> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut imin = 0;
    let mut imax = 0;
    let n = Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax);
    if n < 2 {
        return Ok(undefined);
    }
    if ilevel == Vector_CHANNEL_AVERAGE {
        let mut sum2 = Largo::from(0.0);
        for channel in 1..=me.ny {
            let mut mean = Vector_getMean(me, xmin, xmax, channel)?;
            for i in imin..=imax {
                let mut diff = me.z[p(channel, i)] - mean;
                sum2 += Largo::from(diff * diff);
            }
        }
        return Ok(sqrt((sum2 / Largo::entero((n * me.ny - me.ny))).f64()));
    }
    // Con un canal negativo, Praat lee fuera de los datos.
    if ilevel < 1 { return throw("The channel number should be at least 1.") }
    let mean = Vector_getMean(me, xmin, xmax, ilevel)?;
    let mut sum2 = Largo::from(0.0);
    for i in imin..=imax {
        let diff = me.z[p(ilevel, i)] - mean;
        sum2 += Largo::from(diff * diff);
    }
    Ok(sqrt((sum2 / Largo::entero((n - 1))).f64()))
}
pub fn Vector_addScalar(me: &mut Vector, scalar: f64) {
    for ichan in 1..=me.ny {
        for v_ in me.z.row_mut(ichan as usize).iter_mut() { *v_ += scalar; }
    }
}
pub fn Vector_subtractMean(me: &mut Vector) {
    for ichan in 1..=me.ny {
        centre_VEC_inout(me.z.row_mut(ichan as usize));
    }
}
pub fn Vector_multiplyByScalar(me: &mut Vector, scalar: f64) {
    for ichan in 1..=me.ny {
        for v_ in me.z.row_mut(ichan as usize).iter_mut() { *v_ *= scalar; }
    }
}
pub fn Vector_scale(me: &mut Vector, scale: f64) -> R<()> {
    let extremum = NUMextremum_e_MAT(&me.z)?;
    if extremum != 0.0 {
        Vector_multiplyByScalar(me, scale / extremum);
    }
    Ok(())
}

