// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/FunctionSeries.cpp. Copyright (C) 1993-2020 David Weenink
use crate::comun::*;

pub fn Graphics_polyline_clipTopBottom(g: &mut Graphics, x: &mut [f64], y: &mut [f64], ymin: f64, ymax: f64) -> R<()> {
    let mut index = 1;
    if (x.len() as i64) < 2 {
        return Ok(());
    }
    let mut x1 = x[u(1)];
    let mut y1 = y[u(1)];
    let mut xb = x1;
    let mut yb = y1;
    for i in 2..x.len() as i64 {
        let x2 = x[u(i)];
        let y2 = y[u(i)];
        if !((y1 > ymax && y2 > ymax) || (y1 < ymin && y2 < ymin)) {
            let dxy = (x2 - x1) / (y1 - y2);
            let xcros_max = fma(-(ymax - y1), dxy, x1);
            let xcros_min = fma(-(ymin - y1), dxy, x1);
            if y1 > ymax && y2 < ymax {
                xb = x[u(i - 1)];
                yb = y[u(i - 1)];
                index = i - 1;
                y[u(i - 1)] = ymax;
                x[u(i - 1)] = xcros_max;
            }
            if y1 > ymin && y2 < ymin {
                let mut xe = x[u(i)];
                let mut ye = y[u(i)];
                y[u(i)] = ymin;
                x[u(i)] = xcros_min;
                // «asArgumentToFunctionThatExpectsZeroBasedArray() + index» señala el elemento index + 1 (FunctionSeries.cpp:168).
                g.Graphics_polyline((i - index + 1) as usize, &x[index as usize..], &y[index as usize..])?;
                x[u(index)] = xb;
                y[u(index)] = yb;
                x[u(i)] = xe;
                y[u(i)] = ye;
            }
            if y1 < ymin && y2 > ymin {
                xb = x[u(i - 1)];
                yb = y[u(i - 1)];
                index = i - 1;
                y[u(i - 1)] = ymin;
                x[u(i - 1)] = xcros_min;
            }
            if y1 < ymax && y2 > ymax {
                let xe = x[u(i)];
                let ye = y[u(i)];
                y[u(i)] = ymax;
                x[u(i)] = xcros_max;
                g.Graphics_polyline((i - index + 1) as usize, &x[index as usize..], &y[index as usize..])?;
                x[u(index)] = xb;
                y[u(index)] = yb;
                x[u(i)] = xe;
                y[u(i)] = ye;
            }
        } else {
            index = i;
        }
        y1 = y2;
        x1 = x2;
    }
    if index < x.len() as i64 - 1 {
        g.Graphics_polyline((x.len() as i64 - index) as usize, &x[index as usize..], &y[index as usize..])?;
        x[u(index)] = xb;
        y[u(index)] = yb;
    }
    Ok(())
}
pub fn FunctionSeries_draw(me: &dyn SerieDibujable, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, extrapolate: i64, garnish: bool) -> R<()> {
    let numberOfPoints = 1000;
    let mut x = vec![0.0; (numberOfPoints) as usize];
    let mut y = vec![0.0; (numberOfPoints) as usize];
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let mut fxmin = xmin;
    let mut fxmax = xmax;
    if !(extrapolate != 0) {
        if xmax < me.xmin || xmin > me.xmax {
            return Ok(());
        }
        if xmin < me.xmin {
            fxmin = me.xmin;
        }
        if xmax > me.xmax {
            fxmax = me.xmax;
        }
    }
    if ymax <= ymin {
        let (x1, y1, _, y2) = me.extremos(fxmin, fxmax)?;
        if isdefined(x1) { (ymin, ymax) = (y1, y2); }   // un polinomio de grado menor que 2 no los escribe
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let dx = (fxmax - fxmin) / (numberOfPoints - 1) as f64;
    for i in 1..=numberOfPoints {
        x[u(i)] = fma((i as f64 - 1.0), dx, fxmin);
        y[u(i)] = me.v_evaluate(x[u(i)]);
    }
    Graphics_polyline_clipTopBottom(g, &mut x, &mut y, ymin, ymax)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
pub fn FunctionSeries_drawBasisFunction(me: &dyn SerieDibujable, g: &mut Graphics, index: i64, xmin: f64, xmax: f64, ymin: f64, ymax: f64, extrapolate: i64, garnish: bool) -> R<()> {
    if index < 1 || index > me.numberOfCoefficients {
        return Ok(());
    }
    let mut thee = me.copia();
    let c = thee.funcion_mut();
    c.coefficients.fill(0.0);
    c.coefficients[u(index)] = 1.0;
    c.numberOfCoefficients = index;
    FunctionSeries_draw(&*thee, g, xmin, xmax, ymin, ymax, extrapolate, garnish)?;
    Ok(())
}

/// Las clases de FunctionSeries, con sus métodos virtuales (alg::Serie).
pub trait SerieDibujable: Data { fn f(&self) -> &FunctionSeries; fn funcion_mut(&mut self) -> &mut FunctionSeries; fn copia(&self) -> Box<dyn SerieDibujable>; fn v_evaluate(&self, x: f64) -> f64; fn extremos(&self, x1: f64, x2: f64) -> R<(f64, f64, f64, f64)>; }
macro_rules! series { ($($c:ident)*) => { $(impl SerieDibujable for $c {
    fn f(&self) -> &FunctionSeries { self } fn funcion_mut(&mut self) -> &mut FunctionSeries { self } fn copia(&self) -> Box<dyn SerieDibujable> { Box::new(self.clone()) }
    fn v_evaluate(&self, x: f64) -> f64 { alg::FunctionSeries_evaluate(self, x) } fn extremos(&self, x1: f64, x2: f64) -> R<(f64, f64, f64, f64)> { alg::FunctionSeries_getExtrema(self, x1, x2) }
})* } }
series!(Polynomial LegendreSeries ChebyshevSeries MSpline ISpline);
impl<'a> std::ops::Deref for dyn SerieDibujable + 'a { type Target = FunctionSeries; fn deref(&self) -> &FunctionSeries { self.f() } }
/// El objeto con sus métodos virtuales, desde cualquier `&dyn Data`.
pub fn serie_dibujable(x: &dyn Data) -> &dyn SerieDibujable {
    let a = x.as_any();
    macro_rules! una { ($($c:ident)*) => { $(if let Some(y) = a.downcast_ref::<$c>() { return y })* } }
    una!(Polynomial LegendreSeries ChebyshevSeries MSpline ISpline);
    panic!("no es una FunctionSeries")
}
