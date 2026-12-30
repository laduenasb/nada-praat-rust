// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/HMM.cpp. Copyright (C) 2010-2023 David Weenink, 2015,2017 Paul Boersma
use crate::comun::*;

pub fn HMM_draw(me: &HMM, g: &mut Graphics, garnish: bool) -> R<()> {
    let xwidth = sqrt(me.numberOfStates as f64);
    let rstate = 0.3 / xwidth;
    let r = xwidth / 3.0;
    let xmax = 1.2 * xwidth / 2.0;
    let xmin = -xmax;
    let ymin = xmin;
    let ymax = xmax;
    let mut xs = vec![0.0; (me.numberOfStates) as usize];
    let mut ys = vec![0.0; (me.numberOfStates) as usize];
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    ys[u(1)] = 0.0;
    xs[u(1)] = ys[u(1)];
    if me.numberOfStates > 1 {
        for is in 1..=me.numberOfStates {
            let alpha = -NUMpi + NUMpi * 2.0 * (is - 1) as f64 / me.numberOfStates as f64;
            xs[u(is)] = r * cos(alpha);
            ys[u(is)] = r * sin(alpha);
        }
    }
    let fontSize = g.Graphics_inqFontSize();
    let mut widest_label = "";
    let mut max_width = 0.0;
    for is in 1..=me.numberOfStates {
        let hmms = como::<HMMState>(&*me.states.as_ref().unwrap().items[u(is)]);
        let w = (if hmms.label.is_some() { g.Graphics_textWidth(s(&hmms.label))? } else { 0.0 });
        if w > max_width {
            widest_label = s(&hmms.label);
            max_width = w;
        }
    }
    let mut new_fontSize = fontSize;
    while max_width > 2.0 * rstate && new_fontSize > 4.0 {
        new_fontSize -= 1.0;
        g.Graphics_setFontSize(new_fontSize);
        max_width = g.Graphics_textWidth(widest_label)?;
    }
    g.Graphics_setFontSize(new_fontSize);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for is in 1..=me.numberOfStates {
        let hmms = como::<HMMState>(&*me.states.as_ref().unwrap().items[u(is)]);
        g.Graphics_circle(xs[u(is)], ys[u(is)], rstate);
        g.Graphics_text(xs[u(is)], ys[u(is)], s(&hmms.label));
    }
    let cosb = cos(NUMpi / 10.0);
    let sinb = sin(NUMpi / 10.0);
    for is in 1..=me.numberOfStates {
        let x1 = xs[u(is)];
        let y1 = ys[u(is)];
        for js in 1..=me.numberOfStates {
            if me.transitionProbs[p(is, js)] > 0.0 && is != js {
                let x2 = xs[u(js)];
                let y2 = ys[u(js)];
                let mut dx = x2 - x1;
                let mut dy = y2 - y1;
                let mut h = sqrt(fma(dx, dx, dy * dy));
                let mut cosa = dx / h;
                let mut sina = dy / h;
                let cosabp = fma(cosa, cosb, -(sina * sinb));
                let cosabm = fma(cosa, cosb, sina * sinb);
                let sinabp = fma(cosa, sinb, sina * cosb);
                let sinabm = fma(-cosa, sinb, sina * cosb);
                g.Graphics_arrow(fma(rstate, cosabp, x1), fma(rstate, sinabp, y1), fma(-rstate, cosabm, x2), fma(-rstate, sinabm, y2));
            }
            if is == js {
                let dx = -x1;
                let dy = -y1;
                let h = sqrt(fma(dx, dx, dy * dy));
                let cosa = dx / h;
                let sina = dy / h;
                g.Graphics_doubleArrow(fma(-rstate, cosa, x1), fma(-rstate, sina, y1), fma(-(1.4 * rstate), cosa, x1), fma(-(1.4 * rstate), sina, y1));
            }
        }
    }
    if garnish {
        g.Graphics_drawInnerBox();
    }
    Ok(())
}
pub fn HMM_HMMStateSequence_drawTrellis(me: &HMM, thee: &HMMStateSequence, g: &mut Graphics, connect: bool, garnish: bool) -> R<()> {
    let numberOfTimes = thee.numberOfStrings;
    let mut si = alg::HMM_HMMStateSequence_to_StringsIndex(me, thee)?;
    let xmin = 0.0;
    let xmax = numberOfTimes as f64 + 1.0;
    let ymin = 0.5;
    let ymax = me.numberOfStates as f64 + 0.5;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let r = 0.2 / (if numberOfTimes > me.numberOfStates { numberOfTimes } else { me.numberOfStates }) as f64;
    for it in 1..=numberOfTimes {
        for js in 1..=me.numberOfStates {
            let xc = it as f64;
            let yc = js as f64;
            let x2 = it as f64;
            let y2 = js as f64;
            g.Graphics_circle(xc, yc, r);
            if it > 1 {
                for is in 1..=me.numberOfStates {
                    let indexedConnection = si.classIndex[u(it - 1)] == is && si.classIndex[u(it)] == js;
                    g.Graphics_setLineWidth((if indexedConnection { 2.0 } else { 1.0 }));
                    g.Graphics_setLineType(((if indexedConnection { 0 } else { 1 })) as i32);
                    let x1 = (it - 1) as f64;
                    let y1 = is as f64;
                    if connect || indexedConnection {
                        let a = (y1 - y2) / (x1 - x2);
                        let b = fma(-a, x1, y1);
                        let xs12 = x1 + r / fma(a, a, 1.0);
                        let ys12 = fma(a, xs12, b);
                        let xs21 = x2 - r / fma(a, a, 1.0);
                        let ys21 = fma(a, xs21, b);
                        g.Graphics_line(xs12, ys12, xs21, ys21);
                    }
                }
            }
        }
    }
    g.Graphics_unsetInner();
    g.Graphics_setLineWidth(1.0);
    g.Graphics_setLineType((0) as i32);
    if garnish {
        g.Graphics_drawInnerBox();
        for js in 1..=me.numberOfStates {
            let hmms = como::<HMMState>(&*me.states.as_ref().unwrap().items[u(js)]);
            g.Graphics_markLeft(js as f64, false, false, false, Some(s(&hmms.label)));
        }
        g.Graphics_marksBottomEvery(1.0, 1.0, true, true, false)?;
        g.Graphics_textBottom(true, "Time index");
    }
    Ok(())
}
pub fn HMM_drawBackwardProbabilitiesIllustration(g: &mut Graphics, garnish: bool) -> R<()> {
    let xmin = 0.0;
    let xmax = 1.0;
    let ymin = 0.0;
    let ymax = 1.0;
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let xleft = 0.1;
    let xright = 0.9;
    let r = 0.03;
    let np = 6;
    let dy = (1.0 - 0.3) / (np - 1) as f64;
    let x0 = xleft;
    let y0 = 0.5;
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_circle(x0, y0, r);
    let x = xright;
    let mut y = 0.9;
    for i in 1..=np {
        if i < 4 || i == np {
            g.Graphics_circle(x, y, r);
            let xx = x0 - x;
            let yy = y - y0;
            let c = hypot(xx, yy);
            let cosa = xx / c;
            let sina = yy / c;
            g.Graphics_line(fma(-r, cosa, x0), fma(r, sina, y0), fma(r, cosa, x), fma(-r, sina, y));
        } else if i == 4 {
            let ddy = 3.0 * dy / 4.0;
            g.Graphics_fillCircle(x, y + dy - ddy, 0.5 * r);
            g.Graphics_fillCircle(x, fma(-2.0, ddy, y + dy), 0.5 * r);
            g.Graphics_fillCircle(x, fma(-3.0, ddy, y + dy), 0.5 * r);
        }
        y -= dy;
    }
    if garnish {
        let x1 = fma(1.5, r, xright);
        let x2 = x1 - 0.2;
        let mut y1 = 0.9;
        g.Graphics_setTextAlignment(H::Left, V::Half);
        g.Graphics_text(x1, y1, "%s__1_");
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x2, y1, "%a__%i1_");
        y1 = 0.9 - dy;
        g.Graphics_setTextAlignment(H::Left, V::Half);
        g.Graphics_text(x1, y1, "%s__2_");
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x2, y1, "%a__%i2_");
        y1 = fma(-((np - 1) as f64), dy, 0.9);
        g.Graphics_setTextAlignment(H::Left, V::Half);
        g.Graphics_text(x1, y1, "%s__%N_");
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x2, y1, "%a__%%iN%_");
        g.Graphics_setTextAlignment(H::Right, V::Half);
        g.Graphics_text(fma(-1.5, r, x0), y0, "%s__%i_");
        g.Graphics_setTextAlignment(H::Centre, V::Bottom);
        g.Graphics_text(x0, 0.0, "%t");
        g.Graphics_text(x, 0.0, "%t+1");
        let y3 = 0.10;
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x0, y3, "%\\be__%t_(%i)%");
        g.Graphics_text(x, y3, "%\\be__%t+1_(%j)");
    }
    Ok(())
}
pub fn HMM_drawForwardProbabilitiesIllustration(g: &mut Graphics, garnish: bool) -> R<()> {
    let xmin = 0.0;
    let xmax = 1.0;
    let ymin = 0.0;
    let ymax = 1.0;
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let xleft = 0.1;
    let xright = 0.9;
    let r = 0.03;
    let np = 6;
    let dy = (1.0 - 0.3) / (np - 1) as f64;
    let x0 = xright;
    let y0 = 0.5;
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_circle(x0, y0, r);
    let x = xleft;
    let mut y = 0.9;
    for i in 1..=np {
        if i < 4 || i == np {
            g.Graphics_circle(x, y, r);
            let xx = x0 - x;
            let yy = y - y0;
            let c = hypot(xx, yy);
            let cosa = xx / c;
            let sina = yy / c;
            g.Graphics_line(fma(-r, cosa, x0), fma(r, sina, y0), fma(r, cosa, x), fma(-r, sina, y));
        } else if i == 4 {
            let ddy = 3.0 * dy / 4.0;
            g.Graphics_fillCircle(x, y + dy - ddy, 0.5 * r);
            g.Graphics_fillCircle(x, fma(-2.0, ddy, y + dy), 0.5 * r);
            g.Graphics_fillCircle(x, fma(-3.0, ddy, y + dy), 0.5 * r);
        }
        y -= dy;
    }
    if garnish {
        let x1 = fma(-1.5, r, xleft);
        let x2 = x1 + 0.2;
        let y1 = 0.9;
        g.Graphics_setTextAlignment(H::Right, V::Half);
        g.Graphics_text(x1, y1, "%s__1_");
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x2, y1, "%a__1%j_");
        let y2 = 0.9 - dy;
        g.Graphics_setTextAlignment(H::Right, V::Half);
        g.Graphics_text(x1, y2, "%s__2_");
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x2, y2, "%a__2%j_");
        let y3 = fma(-((np - 1) as f64), dy, 0.9);
        g.Graphics_setTextAlignment(H::Right, V::Half);
        g.Graphics_text(x1, y3, "%s__%N_");
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x2, y3, "%a__%%Nj%_");
        g.Graphics_setTextAlignment(H::Left, V::Half);
        g.Graphics_text(fma(1.5, r, x0), y0, "%s__%j_");
        g.Graphics_setTextAlignment(H::Centre, V::Bottom);
        g.Graphics_text(x, 0.0, "%t");
        g.Graphics_text(x0, 0.0, "%t+1");
        let y4 = 0.10;
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(x, y4, "%\\al__%t_(%i)%");
        g.Graphics_text(x0, y4, "%\\al__%t+1_(%j)");
    }
    Ok(())
}
pub fn HMM_drawForwardAndBackwardProbabilitiesIllustration(g: &mut Graphics, garnish: bool) -> R<()> {
    let xfrac = 0.1;
    let xs = 1.0 / (0.5 - xfrac);
    let r = 0.03;
    let vp = g.Graphics_insetViewport(0.0, 0.5 - xfrac, 0.0, 1.0);
    HMM_drawForwardProbabilitiesIllustration(g, false)?;
    g.Graphics_resetViewport(vp);
    g.Graphics_insetViewport(0.5 + xfrac, 1.0, 0.0, 1.0);
    HMM_drawBackwardProbabilitiesIllustration(g, false)?;
    g.Graphics_resetViewport(vp);
    g.Graphics_setWindow(0.0, xs, 0.0, 1.0)?;
    if garnish {
        let rx1 = fma(xs * 2.0, xfrac, 1.0) + 0.1;
        let rx2 = rx1 + 0.9 - 0.1;
        let y1 = 0.1;
        g.Graphics_line(0.9 + r, 0.5, rx1 - r, 0.5);
        g.Graphics_setTextAlignment(H::Centre, V::Bottom);
        g.Graphics_text(0.9, 0.5 + r, "%s__%i_");
        g.Graphics_text(rx1, 0.5 + r, "%s__%j_");
        g.Graphics_setTextAlignment(H::Centre, V::Top);
        g.Graphics_text(fma(xfrac, xs, 1.0), 0.5, "%a__%%ij%_%b__%j_(O__%t+1_)");
        g.Graphics_setTextAlignment(H::Centre, V::Bottom);
        g.Graphics_text(0.1, 0.0, "%t-1");
        g.Graphics_text(0.9, 0.0, "%t");
        g.Graphics_text(rx1, 0.0, "%t+1");
        g.Graphics_text(rx2, 0.0, "%t+2");
        g.Graphics_setLineType((2) as i32);
        let x4 = rx1 - 0.06;
        let x3 = 0.9 + 0.06;
        g.Graphics_line(x3, 0.7, x3, 0.0);
        g.Graphics_line(x4, 0.7, x4, 0.0);
        g.Graphics_setLineType((0) as i32);
        g.Graphics_arrow(x4, y1, x4 + 0.2, y1);
        g.Graphics_arrow(x3, y1, x3 - 0.2, y1);
        g.Graphics_setTextAlignment(H::Right, V::Bottom);
        g.Graphics_text(x3 - 0.01, y1, "\\al__%t_(i)");
        g.Graphics_setTextAlignment(H::Left, V::Bottom);
        g.Graphics_text(x4 + 0.01, y1, "\\be__%t+1_(j)");
    }
    Ok(())
}
