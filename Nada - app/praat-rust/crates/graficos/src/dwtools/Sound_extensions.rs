// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Sound_extensions.cpp. Copyright (C) 1993-2023 David Weenink, 2017,2024-2026 Paul Boersma
use crate::comun::*;

pub fn Sound_draw_btlr(me: &Sound, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut amin: f64, mut amax: f64, drawingDirection: kSoundDrawingDirection, garnish: bool) -> R<()> {
    let mut xmin = 0.0;
    let mut xmax = 0.0;
    let mut ymin = 0.0;
    let mut ymax = 0.0;
    if tmin == tmax {
        tmin = me.xmin;
        tmax = me.xmax;
    }
    let mut itmin = 0;
    let mut itmax = 0;
    Matrix_getWindowSamplesX(me, tmin, tmax, &mut itmin, &mut itmax)?;
    if amin == amax {
        Matrix_getWindowExtrema(me, itmin, itmax, 1, me.ny, &mut amin, &mut amax);
        if amin == amax {
            amin -= 1.0;
            amax += 1.0;
        }
    }
    if drawingDirection == kSoundDrawingDirection::BOTTOM_TO_TOP {
        xmin = amax;
        xmax = amin;
        ymin = tmin;
        ymax = tmax;
    } else if drawingDirection == kSoundDrawingDirection::TOP_TO_BOTTOM {
        xmin = amin;
        xmax = amax;
        ymin = tmax;
        ymax = tmin;
    } else if drawingDirection == kSoundDrawingDirection::RIGHT_TO_LEFT {
        xmin = tmax;
        xmax = tmin;
        ymin = amin;
        ymax = amax;
    } else {
        xmin = tmin;
        xmax = tmax;
        ymin = amin;
        ymax = amax;
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let mut a1 = me.z[p(1, itmin)];
    let mut t1 = Sampled_indexToX(me, itmin);
    for it in itmin + 1..=itmax {
        let t2 = Sampled_indexToX(me, it);
        let a2 = me.z[p(1, it)];
        if drawingDirection == kSoundDrawingDirection::BOTTOM_TO_TOP || drawingDirection == kSoundDrawingDirection::TOP_TO_BOTTOM {
            g.Graphics_line(a1, t1, a2, t2);
        } else {
            g.Graphics_line(t1, a1, t2, a2);
        }
        a1 = a2;
        t1 = t2;
    }
    if garnish {
        if drawingDirection == kSoundDrawingDirection::BOTTOM_TO_TOP {
            if amin * amax < 0.0 {
                g.Graphics_markBottom(0.0, false, true, true, None);
            }
        } else if drawingDirection == kSoundDrawingDirection::TOP_TO_BOTTOM {
            if amin * amax < 0.0 {
                g.Graphics_markTop(0.0, false, true, true, None);
            }
        } else if drawingDirection == kSoundDrawingDirection::RIGHT_TO_LEFT {
            if amin * amax < 0.0 {
                g.Graphics_markRight(0.0, false, true, true, None);
            }
        } else {
            if amin * amax < 0.0 {
                g.Graphics_markLeft(0.0, false, true, true, None);
            }
        }
        g.Graphics_rectangle(xmin, xmax, ymin, ymax);
    }
    Ok(())
}
pub fn _Sound_garnish(me: &Sound, g: &mut Graphics, tmin: f64, tmax: f64, minimum: f64, maximum: f64) -> R<()> {
    g.Graphics_drawInnerBox();
    g.Graphics_textBottom(true, "Time (s)");
    g.Graphics_marksBottom(2, true, true, false);
    g.Graphics_setWindow(tmin, tmax, fma(-((me.ny - 1) as f64), (maximum - minimum), minimum), maximum)?;
    g.Graphics_markLeft(minimum, true, true, false, None);
    g.Graphics_markLeft(maximum, true, true, false, None);
    if minimum != 0.0 && maximum != 0.0 && (minimum > 0.0) != (maximum > 0.0) {
        g.Graphics_markLeft(0.0, true, true, true, None);
    }
    if me.ny == 2 {
        g.Graphics_setWindow(tmin, tmax, minimum, fma((me.ny - 1) as f64, (maximum - minimum), maximum))?;
        g.Graphics_markRight(minimum, true, true, false, None);
        g.Graphics_markRight(maximum, true, true, false, None);
        if minimum != 0.0 && maximum != 0.0 && (minimum > 0.0) != (maximum > 0.0) {
            g.Graphics_markRight(0.0, true, true, true, None);
        }
    }
    Ok(())
}
pub fn autowindowAndGetWindowSamplesAndAutoscale(me: &Sound, tmin: &mut f64, tmax: &mut f64, minimum: &mut f64, maximum: &mut f64, ixmin: &mut i64, ixmax: &mut i64) -> R<()> {
    if *tmin == *tmax {
        *tmin = me.xmin;
        *tmax = me.xmax;
    }
    Matrix_getWindowSamplesX(me, *tmin, *tmax, ixmin, ixmax)?;
    if *minimum == *maximum {
        Matrix_getWindowExtrema(me, *ixmin, *ixmax, 1, me.ny, minimum, maximum);
        if *minimum == *maximum {
            *minimum -= 1.0;
            *maximum += 1.0;
        }
    }
    Ok(())
}
pub fn Sound_findIntermediatePoint_bs(me: &Sound, ichannel: i64, ileft: i64, left: bool, right: bool, formula: &str, interpreter: &mut Praat, numberOfBisections: i64, x: &mut f64, y: &mut f64) -> R<()> {
    if !(left != right) { return throw("Invalid situation."); }
    if left {
        *x = Matrix_columnToX(me, ileft);
        *y = me.z[p(ichannel, ileft)];
    } else {
        *x = Matrix_columnToX(me, ileft + 1);
        *y = me.z[p(ichannel, ileft + 1)];
    }
    if numberOfBisections < 1 {
        return Ok(());
    }
    let mut xleft = Matrix_columnToX(me, ileft);
    let mut thee = alg::Sound_create(me.ny, me.xmin, me.xmax, 3, 0.5 * me.dx, xleft);
    for channel in 1..=me.ny {
        thee.z[p(channel, 1)] = me.z[p(channel, ileft)];
        thee.z[p(channel, 3)] = me.z[p(channel, ileft + 1)];
    }
    let mut istep = 1;
    let mut xright = xleft + me.dx;
    let mut xmid = 0.0;
    loop {
        xmid = 0.5 * (xleft + xright);
        for channel in 1..=me.ny {
            thee.z[p(channel, 2)] = alg::Vector_getValueAtX(me, xmid, channel, alg::kVector_valueInterpolation::LINEAR);
        }
        compila(interpreter, &thee, formula)?;
        let mut result = 0.0;
        result = celda(interpreter, ichannel, 2)?;
        let mid = (result != 0.0);
        thee.dx *= 0.5;
        if left == mid {
            xleft = xmid;
            for channel in 1..=me.ny {
                thee.z[p(channel, 1)] = thee.z[p(channel, 2)];
            }
            thee.x1 = xleft;
        } else {
            xright = xmid;
            for channel in 1..=me.ny {
                thee.z[p(channel, 3)] = thee.z[p(channel, 2)];
            }
        }
        istep += 1;
        if !(istep < numberOfBisections) { break }
    }
    *x = xmid;
    *y = thee.z[p(ichannel, 2)];
    Ok(())
}
pub fn Sound_drawWhere(me: &mut Sound, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut minimum: f64, mut maximum: f64, garnish: bool, method: &str, numberOfBisections: i64, formula: &str, interpreter: &mut Praat) -> R<()> {
    compila(interpreter, me, formula)?;
    let mut result = 0.0;
    let mut ixmin = 0;
    let mut ixmax = 0;
    autowindowAndGetWindowSamplesAndAutoscale(me, &mut tmin, &mut tmax, &mut minimum, &mut maximum, &mut ixmin, &mut ixmax)?;
    g.Graphics_setInner();
    let mut channel = 1;
    while channel <= me.ny {
        g.Graphics_setWindow(tmin, tmax, fma(-((me.ny - channel) as f64), (maximum - minimum), minimum), fma((channel - 1) as f64, (maximum - minimum), maximum))?;
        if str32str(method, "bars").is_some() || str32str(method, "Bars").is_some() {
            for ix in ixmin..=ixmax {
                result = celda(interpreter, channel, ix)?;
                if result != 0.0 {
                    let mut x = Sampled_indexToX(me, ix);
                    let mut y = me.z[p(channel, ix)];
                    let mut left = fma(-0.5, me.dx, x);
                    let mut right = fma(0.5, me.dx, x);
                    if y > maximum {
                        y = maximum;
                    }
                    if left < tmin {
                        left = tmin;
                    }
                    if right > tmax {
                        right = tmax;
                    }
                    g.Graphics_line(left, y, right, y);
                    g.Graphics_line(left, y, left, minimum);
                    g.Graphics_line(right, y, right, minimum);
                }
            }
        } else if str32str(method, "poles").is_some() || str32str(method, "Poles").is_some() {
            for ix in ixmin..=ixmax {
                result = celda(interpreter, channel, ix)?;
                if result != 0.0 {
                    let mut x = Sampled_indexToX(me, ix);
                    let mut y = me.z[p(channel, ix)];
                    if y > maximum {
                        y = maximum;
                    }
                    if y < minimum {
                        y = minimum;
                    }
                    g.Graphics_line(x, 0.0, x, y);
                }
            }
        } else if str32str(method, "speckles").is_some() || str32str(method, "Speckles").is_some() {
            for ix in ixmin..=ixmax {
                result = celda(interpreter, channel, ix)?;
                if result != 0.0 {
                    let x = Sampled_indexToX(me, ix);
                    g.Graphics_speckle(x, me.z[p(channel, ix)]);
                }
            }
        } else {
            result = celda(interpreter, channel, 1)?;
            let mut previous = (result != 0.0);
            let mut istart = ixmin;
            let mut xb = 0.0;
            let mut yb = 0.0;
            let mut xe = 0.0;
            let mut ye = 0.0;
            for ix in ixmin + 1..=ixmax {
                result = celda(interpreter, channel, ix)?;
                let current = (result != 0.0);
                if previous && !current {
                    xb = Matrix_columnToX(me, ix - 1);
                    yb = me.z[p(channel, ix - 1)];
                    if ix - istart > 1 {
                        let x1 = Matrix_columnToX(me, istart);
                        g.Graphics_function(me.z.row(channel as usize), (istart) as usize, (ix - 1) as usize, x1, xb)?;
                    }
                    Sound_findIntermediatePoint_bs(me, channel, ix - 1, previous, current, formula, interpreter, numberOfBisections, &mut xe, &mut ye)?;
                    g.Graphics_line(xb, yb, xe, ye);
                    compila(interpreter, me, formula)?;
                } else if !previous && current {
                    istart = ix;
                    Sound_findIntermediatePoint_bs(me, channel, ix - 1, previous, current, formula, interpreter, numberOfBisections, &mut xb, &mut yb)?;
                    xe = Sampled_indexToX(me, ix);
                    ye = me.z[p(channel, ix)];
                    g.Graphics_line(xb, yb, xe, ye);
                    compila(interpreter, me, formula)?;
                }
                previous = current;
            }
            if previous && ixmax - istart > 0 {
                xb = Matrix_columnToX(me, istart);
                xe = Matrix_columnToX(me, ixmax);
                g.Graphics_function(me.z.row(channel as usize), (istart) as usize, (ixmax) as usize, xb, xe)?;
            }
        }
        channel += 1;
    }
    g.Graphics_setWindow(tmin, tmax, minimum, maximum)?;
    if garnish && me.ny == 2 {
        g.Graphics_line(tmin, 0.5 * (minimum + maximum), tmax, 0.5 * (minimum + maximum));
    }
    g.Graphics_unsetInner();
    if garnish {
        _Sound_garnish(me, g, tmin, tmax, minimum, maximum)?;
    }
    Ok(())
}
pub fn Sound_paintWhere(me: &Sound, g: &mut Graphics, colour: Colour, mut tmin: f64, mut tmax: f64, mut minimum: f64, mut maximum: f64, level: f64, garnish: bool, numberOfBisections: i64, formula: &str, interpreter: &mut Praat) -> R<()> {
    let _ = (|| -> R<()> {
        compila(interpreter, me, formula)?;
        let mut result = 0.0;
        let mut ixmin = 0;
        let mut ixmax = 0;
        autowindowAndGetWindowSamplesAndAutoscale(me, &mut tmin, &mut tmax, &mut minimum, &mut maximum, &mut ixmin, &mut ixmax)?;
        g.Graphics_setColour(colour);
        g.Graphics_setInner();
        for channel in 1..=me.ny {
            g.Graphics_setWindow(tmin, tmax, fma(-((me.ny - channel) as f64), (maximum - minimum), minimum), fma((channel - 1) as f64, (maximum - minimum), maximum))?;
            let mut current: bool = false;
            let mut previous = true;
            let mut fill = false;
            let mut tmini = tmin;
            let mut tmaxi = tmax;
            let mut xe = 0.0;
            let mut ye = 0.0;
            let mut ix = ixmin;
            loop {
                result = celda(interpreter, channel, ix)?;
                current = (result != 0.0);
                if ix == ixmin {
                    previous = current;
                }
                if previous != current {
                    Sound_findIntermediatePoint_bs(me, channel, ix - 1, previous, current, formula, interpreter, numberOfBisections, &mut xe, &mut ye)?;
                    if current {
                        tmini = xe;
                    } else {
                        tmaxi = xe;
                        fill = true;
                    }
                    compila(interpreter, me, formula)?;
                }
                if ix == ixmax && current {
                    tmaxi = tmax;
                    fill = true;
                }
                if fill {
                    let mut him = alg::Sound_to_Polygon(me, channel, tmini, tmaxi, minimum, maximum, level)?;
                    g.Graphics_fillArea((him.numberOfPoints) as usize, &him.x, &him.y)?;
                    fill = false;
                }
                previous = current;
                if !({ ix += 1; ix } <= ixmax) { break }
            }
        }
        g.Graphics_setWindow(tmin, tmax, minimum, maximum)?;
        if garnish && me.ny == 2 {
            g.Graphics_line(tmin, 0.5 * (minimum + maximum), tmax, 0.5 * (minimum + maximum));
        }
        g.Graphics_unsetInner();
        if garnish {
            _Sound_garnish(me, g, tmin, tmax, minimum, maximum)?;
        }
        Ok(())
    })();
    Ok(())
}
pub fn Sounds_paintEnclosed(me: &Sound, thee: &Sound, g: &mut Graphics, colour: Colour, mut tmin: f64, mut tmax: f64, mut minimum: f64, mut maximum: f64, garnish: bool) -> R<()> {
    let _ = (|| -> R<()> {
        let mut ixmin = 0;
        let mut ixmax = 0;
        let numberOfChannels = max(me.ny, thee.ny);
        let mut min1 = minimum;
        let mut max1 = maximum;
        let mut tmin1 = tmin;
        let mut tmax1 = tmax;
        let mut min2 = min1;
        let mut max2 = max1;
        let mut tmin2 = tmin1;
        let mut tmax2 = tmax1;
        let xmin = max(me.xmin, thee.xmin);
        let xmax = min(me.xmax, thee.xmax);
        if xmax <= xmin {
            return Ok(());
        }
        if tmin >= tmax {
            tmin = xmin;
            tmax = xmax;
        }
        autowindowAndGetWindowSamplesAndAutoscale(thee, &mut tmin1, &mut tmax1, &mut min1, &mut max1, &mut ixmin, &mut ixmax)?;
        autowindowAndGetWindowSamplesAndAutoscale(me, &mut tmin2, &mut tmax2, &mut min2, &mut max2, &mut ixmin, &mut ixmax)?;
        minimum = min(min1, min2);
        maximum = max(max1, max2);
        g.Graphics_setColour(colour);
        g.Graphics_setInner();
        for channel in 1..=numberOfChannels {
            let mut him = alg::Sounds_to_Polygon_enclosed(me, thee, channel, tmin, tmax, minimum, maximum)?;
            g.Graphics_setWindow(tmin, tmax, fma(-((numberOfChannels - channel) as f64), (maximum - minimum), minimum), fma((channel - 1) as f64, (maximum - minimum), maximum))?;
            g.Graphics_fillArea((him.numberOfPoints) as usize, &him.x, &him.y)?;
        }
        g.Graphics_setWindow(tmin, tmax, minimum, maximum)?;
        if garnish && (me.ny == 2 || thee.ny == 2) {
            g.Graphics_line(tmin, 0.5 * (minimum + maximum), tmax, 0.5 * (minimum + maximum));
        }
        g.Graphics_unsetInner();
        if garnish {
            _Sound_garnish(if me.ny == 2 { me } else { thee }, g, tmin, tmax, minimum, maximum)?;
        }
        Ok(())
    })();
    Ok(())
}
