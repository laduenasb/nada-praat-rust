// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/TextGrid_Sound.cpp. Copyright (C) 1992-2020,2022,2024-2026 Paul Boersma
use crate::comun::*;

pub fn TextGrid_Sound_draw(me: &TextGrid, sound: Option<&Sound>, g: &mut Graphics, mut tmin: f64, mut tmax: f64, showBoundaries: bool, useTextStyles: bool, garnish: bool) -> R<()> {
    let numberOfTiers = me.tiers.as_ref().unwrap().items.len() as i64;
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    g.Graphics_setInner();
    g.Graphics_setWindow(tmin, tmax, fma(-0.5, numberOfTiers as f64, -1.0), 1.0)?;
    let mut first = 0;
    let mut last = 0;
    if let Some(sound) = sound.filter(|s| Sampled_getWindowSamples(s, tmin, tmax, &mut first, &mut last) > 1) {
        g.Graphics_setLineType((1) as i32);
        g.Graphics_line(tmin, 0.0, tmax, 0.0);
        g.Graphics_setLineType((0) as i32);
        g.Graphics_function(sound.z.row(1 as usize), (first) as usize, (last) as usize, Sampled_indexToX(sound, first), Sampled_indexToX(sound, last))?;
    }
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setPercentSignIsItalic(useTextStyles);
    g.Graphics_setNumberSignIsBold(useTextStyles);
    g.Graphics_setCircumflexIsSuperscript(useTextStyles);
    g.Graphics_setUnderscoreIsSubscript(useTextStyles);
    for itier in 1..=numberOfTiers {
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(itier)];
        let ymin = fma(-0.5, itier as f64, -1.0);
        let ymax = ymin + 0.5;
        g.Graphics_rectangle(tmin, tmax, ymin, ymax);
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            let ninterval = tier.intervals.at.len() as i64;
            for iinterval in 1..=ninterval {
                let interval = &tier.intervals.at[u(iinterval)];
                let intmin = Melder_clippedLeft(tmin, interval.xmin);
                let intmax = Melder_clippedRight(interval.xmax, tmax);
                if intmin >= intmax {
                    continue;
                }
                if showBoundaries && intmin > tmin && intmin < tmax {
                    g.Graphics_setLineType((1) as i32);
                    g.Graphics_line(intmin, -1.0, intmin, 1.0);
                    g.Graphics_setLineType((0) as i32);
                }
                if intmin > tmin && intmin < tmax {
                    g.Graphics_line(intmin, ymin, intmin, ymax);
                }
                if interval.text.is_some() && intmax >= tmin && intmin <= tmax {
                    let t1 = if tmin > intmin { tmin } else { intmin };
                    let t2 = if tmax < intmax { tmax } else { intmax };
                    g.Graphics_text(0.5 * (t1 + t2), 0.5 * (ymin + ymax), s(&interval.text));
                }
            }
        } else {
            let tier = como::<TextTier>(anyTier);
            let numberOfPoints = tier.points.at.len() as i64;
            for ipoint in 1..=numberOfPoints {
                let point = &tier.points.at[u(ipoint)];
                let t = point.number;
                if t > tmin && t < tmax {
                    if showBoundaries {
                        g.Graphics_setLineType((1) as i32);
                        g.Graphics_line(t, -1.0, t, 1.0);
                        g.Graphics_setLineType((0) as i32);
                    }
                    g.Graphics_line(t, ymin, t, fma(0.8, ymin, 0.2 * ymax));
                    g.Graphics_line(t, fma(0.2, ymin, 0.8 * ymax), t, ymax);
                    if point.mark.is_some() {
                        g.Graphics_text(t, 0.5 * (ymin + ymax), s(&point.mark));
                    }
                }
            }
        }
    }
    g.Graphics_setPercentSignIsItalic(true);
    g.Graphics_setNumberSignIsBold(true);
    g.Graphics_setCircumflexIsSuperscript(true);
    g.Graphics_setUnderscoreIsSubscript(true);
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
    }
    Ok(())
}
pub fn autoMarks(g: &mut Graphics, ymin: f64, ymax: f64, haveDottedLines: bool) -> R<()> {
    let dy = ymax - ymin;
    if dy < 26.0 {
        let mut imin = Melder_iroundUp((ymin + 2.0) / 5.0)?;
        let mut imax = Melder_ifloor((ymax - 2.0) / 5.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 5.0, true, true, haveDottedLines, None);
        }
    } else if dy < 110.0 {
        let mut imin = Melder_iroundUp((ymin + 8.0) / 20.0)?;
        let mut imax = Melder_ifloor((ymax - 8.0) / 20.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 20.0, true, true, haveDottedLines, None);
        }
    } else if dy < 260.0 {
        let mut imin = Melder_iroundUp((ymin + 20.0) / 50.0)?;
        let mut imax = Melder_ifloor((ymax - 20.0) / 50.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 50.0, true, true, haveDottedLines, None);
        }
    } else if dy < 510.0 {
        let imin = Melder_iroundUp((ymin + 40.0) / 100.0)?;
        let imax = Melder_ifloor((ymax - 40.0) / 100.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 100.0, true, true, haveDottedLines, None);
        }
    }
    Ok(())
}
pub fn autoMarks_logarithmic(g: &mut Graphics, ymin: f64, ymax: f64, haveDottedLines: bool) -> R<()> {
    let fy = ymax / ymin;
    for i in -12..=12 {
        let power = pow(10.0, i as f64);
        let mut y = power;
        if y > ymin * 1.2 && y < ymax / 1.2 {
            g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
        }
        if fy > 2100.0 {} else if fy > 210.0 {
            y = 3.0 * power;
            if y > ymin * 1.2 && y < ymax / 1.2 {
                g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
            }
        } else {
            y = 2.0 * power;
            if y > ymin * 1.2 && y < ymax / 1.2 {
                g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
            }
            y = 5.0 * power;
            if y > ymin * 1.2 && y < ymax / 1.2 {
                g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
            }
            if fy < 21.0 {
                y = 3.0 * power;
                if y > ymin * 1.2 && y < ymax / 1.2 {
                    g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
                }
                y = 7.0 * power;
                if y > ymin * 1.2 && y < ymax / 1.2 {
                    g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
                }
            }
            if fy < 4.1 {
                y = 1.5 * power;
                if y > ymin * 1.2 && y < ymax / 1.2 {
                    g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
                }
                y = 4.0 * power;
                if y > ymin * 1.2 && y < ymax / 1.2 {
                    g.Graphics_markLeftLogarithmic(y, true, true, haveDottedLines, None)?;
                }
            }
        }
    }
    Ok(())
}
pub fn autoMarks_semitones(g: &mut Graphics, ymin: f64, ymax: f64, haveDottedLines: bool) -> R<()> {
    let dy = ymax - ymin;
    if dy < 16.0 {
        let mut imin = Melder_iroundUp((ymin + 1.2) / 3.0)?;
        let mut imax = Melder_ifloor((ymax - 1.2) / 3.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 3.0, true, true, haveDottedLines, None);
        }
    } else if dy < 32.0 {
        let mut imin = Melder_iroundUp((ymin + 2.4) / 6.0)?;
        let mut imax = Melder_ifloor((ymax - 2.4) / 6.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 6.0, true, true, haveDottedLines, None);
        }
    } else if dy < 64.0 {
        let mut imin = Melder_iroundUp((ymin + 4.8) / 12.0)?;
        let mut imax = Melder_ifloor((ymax - 4.8) / 12.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 12.0, true, true, haveDottedLines, None);
        }
    } else if dy < 128.0 {
        let imin = Melder_iroundUp((ymin + 9.6) / 24.0)?;
        let imax = Melder_ifloor((ymax - 9.6) / 24.0)?;
        for i in imin..=imax {
            g.Graphics_markLeft(i as f64 * 24.0, true, true, haveDottedLines, None);
        }
    }
    Ok(())
}
pub fn TextGrid_Pitch_drawSeparately(grid: &TextGrid, pitch: &Pitch, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, showBoundaries: bool, useTextStyles: bool, garnish: bool, speckle: bool, unit: kPitch_unit) -> R<()> {
    let numberOfTiers = grid.tiers.as_ref().unwrap().items.len() as i64;
    Function_unidirectionalAutowindow(grid, &mut tmin, &mut tmax);
    if Function_isUnitLogarithmic(pitch, Pitch_LEVEL_FREQUENCY, unit.0 as i64) {
        fmin = Function_convertStandardToSpecialUnit(pitch, fmin, Pitch_LEVEL_FREQUENCY, unit.0 as i64);
        fmax = Function_convertStandardToSpecialUnit(pitch, fmax, Pitch_LEVEL_FREQUENCY, unit.0 as i64);
    }
    if unit == kPitch_unit::HERTZ_LOGARITHMIC {
        Pitch_draw(pitch, g, tmin, tmax, pow(10.0, fma(-(0.25 * (fmax - fmin)), numberOfTiers as f64, fmin)), pow(10.0, fmax), false, speckle, unit)?;
    } else {
        Pitch_draw(pitch, g, tmin, tmax, fma(-(0.25 * (fmax - fmin)), numberOfTiers as f64, fmin), fmax, false, speckle, unit)?;
    }
    TextGrid_Sound_draw(grid, None, g, tmin, tmax, showBoundaries, useTextStyles, false)?;
    g.Graphics_setWindow(tmin, tmax, fma(-(0.25 * (fmax - fmin)), numberOfTiers as f64, fmin), fmax)?;
    if unit == kPitch_unit::HERTZ_LOGARITHMIC {
        fmin = pow(10.0, fmin);
        fmax = pow(10.0, fmax);
    }
    if garnish {
        g.Graphics_drawInnerBox();
        if unit == kPitch_unit::HERTZ_LOGARITHMIC {
            g.Graphics_markLeftLogarithmic(fmin, true, true, false, None)?;
            g.Graphics_markLeftLogarithmic(fmax, true, true, false, None)?;
            autoMarks_logarithmic(g, fmin, fmax, false)?;
        } else if unit == kPitch_unit::SEMITONES_100 {
            g.Graphics_markLeft(fmin, true, true, false, None);
            g.Graphics_markLeft(fmax, true, true, false, None);
            autoMarks_semitones(g, fmin, fmax, false)?;
        } else {
            g.Graphics_markLeft(fmin, true, true, false, None);
            g.Graphics_markLeft(fmax, true, true, false, None);
            autoMarks(g, fmin, fmax, false)?;
        }
        g.Graphics_textLeft(true, &format!("{}", format!("Pitch ({})", Function_getUnitText(pitch, Pitch_LEVEL_FREQUENCY, unit.0 as i64, Function_UNIT_TEXT_GRAPHICAL))));
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
    }
    Ok(())
}
pub fn TextGrid_Pitch_draw(grid: &TextGrid, pitch: &Pitch, g: &mut Graphics, tierNumber: i64, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, fontSize: f64, useTextStyles: bool, horizontalAlignment: i64, garnish: bool, speckle: bool, unit: kPitch_unit) -> R<()> {
    (|| -> R<()> {
        let anyTier = TextGrid_checkSpecifiedTierNumberWithinRange(grid, tierNumber)?;
        let oldFontSize = g.Graphics_inqFontSize();
        Pitch_draw(pitch, g, tmin, tmax, fmin, fmax, garnish, speckle, unit)?;
        Function_unidirectionalAutowindow(grid, &mut tmin, &mut tmax);
        let mut pitchTier = Pitch_to_PitchTier(pitch)?;
        if Function_isUnitLogarithmic(pitch, Pitch_LEVEL_FREQUENCY, unit.0 as i64) {
            fmin = Function_convertStandardToSpecialUnit(pitch, fmin, Pitch_LEVEL_FREQUENCY, unit.0 as i64);
            fmax = Function_convertStandardToSpecialUnit(pitch, fmax, Pitch_LEVEL_FREQUENCY, unit.0 as i64);
        }
        g.Graphics_setTextAlignment(kGraphics_horizontalAlignment(horizontalAlignment as i32).into(), V::Bottom);
        g.Graphics_setInner();
        g.Graphics_setFontSize(fontSize);
        g.Graphics_setPercentSignIsItalic(useTextStyles);
        g.Graphics_setNumberSignIsBold(useTextStyles);
        g.Graphics_setCircumflexIsSuperscript(useTextStyles);
        g.Graphics_setUnderscoreIsSubscript(useTextStyles);
        if let Some(tier) = anyTier.as_any().downcast_ref::<IntervalTier>() {
            for i in 1..=tier.intervals.at.len() as i64 {
                let interval = &tier.intervals.at[u(i)];
                if interval.text.is_none() || car(s(&interval.text), 0) == '\0' {
                    continue;
                }
                let tleft = Melder_clippedLeft(pitch.xmin, interval.xmin);
                let tright = Melder_clippedRight(interval.xmax, pitch.xmax);
                let tmid = 0.5 * (tleft + tright);
                if tmid < tmin || tmid > tmax {
                    continue;
                }
                let mut f0 = Function_convertStandardToSpecialUnit(pitch, alg::RealTier_getValueAtTime(&pitchTier, tmid), Pitch_LEVEL_FREQUENCY, unit.0 as i64);
                if f0 < fmin || f0 > fmax {
                    continue;
                }
                g.Graphics_text(if horizontalAlignment == 0 { tleft } else { if horizontalAlignment == 2 { tright } else { tmid } }, f0, s(&interval.text));
            }
        } else {
            let tier = como::<TextTier>(anyTier);
            for i in 1..=tier.points.at.len() as i64 {
                let point = &tier.points.at[u(i)];
                let t = point.number;
                if point.mark.is_none() || car(s(&point.mark), 0) == '\0' {
                    continue;
                }
                if t < tmin || t > tmax {
                    continue;
                }
                let f0 = Function_convertStandardToSpecialUnit(pitch, alg::RealTier_getValueAtTime(&pitchTier, t), Pitch_LEVEL_FREQUENCY, unit.0 as i64);
                if f0 < fmin || f0 > fmax {
                    continue;
                }
                g.Graphics_text(t, f0, s(&point.mark));
            }
        }
        g.Graphics_setPercentSignIsItalic(true);
        g.Graphics_setNumberSignIsBold(true);
        g.Graphics_setCircumflexIsSuperscript(true);
        g.Graphics_setUnderscoreIsSubscript(true);
        g.Graphics_setFontSize(oldFontSize);
        g.Graphics_unsetInner();
        Ok(())
    })().context(|| format!("{} & {}: not drawn.", messageName(grid), messageName(pitch)))
}
