// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Pitch.cpp. Copyright (C) 1992-2009,2011,2012,2014-2023 Paul Boersma
use crate::comun::*;

pub fn Pitch_isVoiced_i(me: &Pitch, iframe: i64) -> bool {
    isdefined(Sampled_getValueAtSample(me, iframe, Pitch_LEVEL_FREQUENCY, kPitch_unit::HERTZ.0 as i64))
}
pub fn Pitch_drawInside(me: &Pitch, g: &mut Graphics, xmin: f64, xmax: f64, fmin: f64, fmax: f64, speckle: bool, unit: kPitch_unit) -> R<()> {
    Sampled_drawInside(me, g, xmin, xmax, fmin, fmax, speckle, Pitch_LEVEL_FREQUENCY, unit.0 as i64)?;
    Ok(())
}
pub fn Pitch_draw(me: &Pitch, g: &mut Graphics, tmin: f64, tmax: f64, fmin: f64, fmax: f64, garnish: bool, speckle: bool, unit: kPitch_unit) -> R<()> {
    g.Graphics_setInner();
    Pitch_drawInside(me, g, tmin, tmax, fmin, fmax, speckle, unit)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textLeft(true, &format!("{}", format!("Pitch ({})", Function_getUnitText(me, Pitch_LEVEL_FREQUENCY, unit.0 as i64, Function_UNIT_TEXT_GRAPHICAL))));
        if Function_isUnitLogarithmic(me, Pitch_LEVEL_FREQUENCY, unit.0 as i64) {
            g.Graphics_marksLeftLogarithmic(6, true, true, false)?;
        } else {
            g.Graphics_marksLeft(2, true, true, false);
        }
    }
    Ok(())
}
