// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch_to_PitchTier.cpp. Copyright (C) 1992-2005,2007,2009-2012,2014-2020 Paul Boersma
use crate::comun::*;

pub fn Pitch_to_PitchTier(me: &Pitch) -> R<PitchTier> {
    (|| -> R<PitchTier> {
        let mut you = PitchTier_create(me.xmin, me.xmax)?;
        for i in 1..=me.nx {
            let frequency = me.frames[u(i)].candidates[u(1)].frequency;
            if Pitch_util_frequencyIsVoiced(frequency, me.ceiling) {
                let time = Sampled_indexToX(me, i);
                alg::RealTier_addPoint(&mut you, time, frequency);
            }
        }
        Ok(you)
    })().context(|| format!("{}: not converted to PitchTier.", messageName(me)))
}
pub fn Pitch_line(me: &Pitch, graphics: &mut Graphics, tmin: f64, fleft: f64, tmax: f64, fright: f64, nonPeriodicLineType: i64) -> R<()> {
    let lineType = graphics.Graphics_inqLineType();
    let lineWidth = graphics.Graphics_inqLineWidth();
    let slope = (fright - fleft) / (tmax - tmin);
    let imin = Melder_clippedLeft(1, Sampled_xToNearestIndex(me, tmin)?);
    let imax = Melder_clippedRight(Sampled_xToNearestIndex(me, tmax)?, me.nx);
    for i in imin..=imax {
        if !Pitch_isVoiced_i(me, i) {
            if nonPeriodicLineType == 2 {
                continue;
            }
            graphics.Graphics_setLineType((1) as i32);
            graphics.Graphics_setLineWidth(0.67 * lineWidth);
        } else if nonPeriodicLineType != 2 {
            graphics.Graphics_setLineWidth(2.0 * lineWidth);
        }
        let mut tleft = fma(-0.5, me.dx, Sampled_indexToX(me, i));
        let mut tright = tleft + me.dx;
        Melder_clipLeft(tmin, &mut tleft);
        Melder_clipRight(&mut tright, tmax);
        graphics.Graphics_line(tleft, fma((tleft - tmin), slope, fleft), tright, fma((tright - tmin), slope, fleft));
        graphics.Graphics_setLineType((lineType) as i32);
        graphics.Graphics_setLineWidth(lineWidth);
    }
    Ok(())
}
pub fn PitchTier_Pitch_draw(me: &PitchTier, uv: &Pitch, graphics: &mut Graphics, mut tmin: f64, mut tmax: f64, fmin: f64, fmax: f64, nonPeriodicLineType: i64, garnish: bool, method: &str) -> R<()> {
    if nonPeriodicLineType == 0 {
        PitchTier_draw(me, graphics, tmin, tmax, fmin, fmax, garnish, method)?;
        return Ok(());
    }
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    graphics.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
    graphics.Graphics_setInner();
    let imin = AnyTier_timeToHighIndex(me, tmin);
    let imax = AnyTier_timeToLowIndex(me, tmax);
    if me.points.at.len() as i64 == 0 {} else if imax < imin {
        let fleft = alg::RealTier_getValueAtTime(me, tmin);
        let fright = alg::RealTier_getValueAtTime(me, tmax);
        Pitch_line(uv, graphics, tmin, fleft, tmax, fright, nonPeriodicLineType)?;
    } else {
        for i in imin..=imax {
            let point = &me.points.at[u(i)];
            let time = point.number;
            let frequency = point.value;
            graphics.Graphics_speckle(time, frequency);
            if i == 1 {
                Pitch_line(uv, graphics, tmin, frequency, time, frequency, nonPeriodicLineType)?;
            } else if i == imin {
                Pitch_line(uv, graphics, time, frequency, tmin, alg::RealTier_getValueAtTime(me, tmin), nonPeriodicLineType)?;
            }
            if i == me.points.at.len() as i64 {
                Pitch_line(uv, graphics, time, frequency, tmax, frequency, nonPeriodicLineType)?;
            } else if i == imax {
                Pitch_line(uv, graphics, time, frequency, tmax, alg::RealTier_getValueAtTime(me, tmax), nonPeriodicLineType)?;
            } else {
                let pointRight = &me.points.at[u(i + 1)];
                Pitch_line(uv, graphics, time, frequency, pointRight.number, pointRight.value, nonPeriodicLineType)?;
            }
        }
    }
    graphics.Graphics_unsetInner();
    if garnish {
        graphics.Graphics_drawInnerBox();
        graphics.Graphics_textBottom(true, "Time (s)");
        graphics.Graphics_marksBottom(2, true, true, false);
        graphics.Graphics_marksLeft(2, true, true, false);
        graphics.Graphics_textLeft(true, "Frequency (Hz)");
    }
    Ok(())
}
