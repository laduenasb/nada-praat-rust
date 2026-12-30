// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sampled.cpp. Copyright (C) 1992-2005,2007,2008,2011,2012,2014-2021,2023-2025 Paul Boersma
use crate::comun::*;

pub fn Sampled_speckleInside(me: &dyn Muestras, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, levelNumber: i64, unit: i64) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut ixmin = 0;
    let mut ixmax = 0;
    let numberOfSamples = Sampled_getWindowSamples(me, xmin, xmax, &mut ixmin, &mut ixmax);
    if numberOfSamples <= 0 {
        return Ok(());
    }
    if Function_isUnitLogarithmic(me, levelNumber, unit) {
        ymin = Function_convertStandardToSpecialUnit(me, ymin, levelNumber, unit);
        ymax = Function_convertStandardToSpecialUnit(me, ymax, levelNumber, unit);
    }
    if ymax <= ymin {
        return Ok(());
    }
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    for ix in ixmin..=ixmax {
        let value = Sampled_getValueAtSample(me, ix, levelNumber, unit);
        if isdefined(value) {
            let x = Sampled_indexToX(me, ix);
            if value >= ymin && value <= ymax {
                g.Graphics_speckle(x, value);
            }
        }
    }
    Ok(())
}
pub fn Sampled_drawInside(me: &dyn Muestras, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, speckle: bool, levelNumber: i64, unit: i64) -> R<()> {
    let _ = (|| -> R<()> {
        if speckle {
            Sampled_speckleInside(me, g, xmin, xmax, ymin, ymax, levelNumber, unit)?;
            return Ok(());
        }
        Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
        let mut ixmin = 0;
        let mut ixmax = 0;
        let mut startOfDefinedStretch = -1;
        let numberOfSamples = Sampled_getWindowSamples(me, xmin, xmax, &mut ixmin, &mut ixmax);
        if numberOfSamples <= 0 {
            return Ok(());
        }
        if Function_isUnitLogarithmic(me, levelNumber, unit) {
            ymin = Function_convertStandardToSpecialUnit(me, ymin, levelNumber, unit);
            ymax = Function_convertStandardToSpecialUnit(me, ymax, levelNumber, unit);
        }
        if ymax <= ymin {
            return Ok(());
        }
        g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
        let lowIndex = ixmin - 1;
        let highIndex = ixmax + 1;
        let nbuffer = highIndex - lowIndex + 1;
        let mut xarray = Corrido::new(nbuffer, lowIndex);
        let mut yarray = Corrido::new(nbuffer, lowIndex);
        let mut previousValue = Sampled_getValueAtSample(me, lowIndex, levelNumber, unit);
        if isdefined(previousValue) {
            startOfDefinedStretch = lowIndex;
            xarray[u(lowIndex)] = Sampled_indexToX(me, lowIndex);
            yarray[u(lowIndex)] = previousValue;
        }
        for ix in ixmin..=ixmax {
            let mut x = Sampled_indexToX(me, ix);
            let mut value = Sampled_getValueAtSample(me, ix, levelNumber, unit);
            if isdefined(value) {
                if isdefined(previousValue) {
                    xarray[u(ix)] = x;
                    yarray[u(ix)] = value;
                } else {
                    startOfDefinedStretch = ix - 1;
                    xarray[u(ix - 1)] = fma(-0.5, me.dx, x);
                    yarray[u(ix - 1)] = value;
                    xarray[u(ix)] = x;
                    yarray[u(ix)] = value;
                }
            } else if isdefined(previousValue) {
                if ix > ixmin {
                    xarray[u(ix)] = fma(-0.5, me.dx, x);
                    yarray[u(ix)] = previousValue;
                    if xarray[u(startOfDefinedStretch)] < xmin {
                        let mut phase = (xmin - xarray[u(startOfDefinedStretch)]) / me.dx;
                        xarray[u(startOfDefinedStretch)] = xmin;
                        yarray[u(startOfDefinedStretch)] = fma(phase, yarray[u(startOfDefinedStretch + 1)], (1.0 - phase) * yarray[u(startOfDefinedStretch)]);
                    }
                    g.Graphics_polyline((ix + 1 - startOfDefinedStretch) as usize, xarray.desde(startOfDefinedStretch), yarray.desde(startOfDefinedStretch))?;
                }
                startOfDefinedStretch = -1;
            }
            previousValue = value;
        }
        if startOfDefinedStretch > -1 {
            let x = Sampled_indexToX(me, highIndex);
            let value = Sampled_getValueAtSample(me, ixmax + 1, levelNumber, unit);
            if isdefined(value) {
                xarray[u(highIndex)] = x;
                yarray[u(highIndex)] = value;
            } else {
                xarray[u(highIndex)] = fma(-0.5, me.dx, x);
                yarray[u(highIndex)] = previousValue;
            }
            if xarray[u(startOfDefinedStretch)] < xmin {
                let mut phase = (xmin - xarray[u(startOfDefinedStretch)]) / me.dx;
                xarray[u(startOfDefinedStretch)] = xmin;
                yarray[u(startOfDefinedStretch)] = fma(phase, yarray[u(startOfDefinedStretch + 1)], (1.0 - phase) * yarray[u(startOfDefinedStretch)]);
            }
            if xarray[u(highIndex)] > xmax {
                let phase = (xarray[u(highIndex)] - xmax) / me.dx;
                xarray[u(highIndex)] = xmax;
                yarray[u(highIndex)] = fma(phase, yarray[u(ixmax)], (1.0 - phase) * yarray[u(highIndex)]);
            }
            g.Graphics_polyline((ixmax + 2 - startOfDefinedStretch) as usize, xarray.desde(startOfDefinedStretch), yarray.desde(startOfDefinedStretch))?;
        }
        Ok(())
    })();
    Ok(())
}
