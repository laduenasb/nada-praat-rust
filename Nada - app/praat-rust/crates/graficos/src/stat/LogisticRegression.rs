// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/LogisticRegression.cpp. Copyright (C) 2005-2012,2015-2023 Paul Boersma
use crate::comun::*;

pub fn LogisticRegression_drawBoundary(me: &LogisticRegression, graphics: &mut Graphics, colx: i64, mut xleft: f64, mut xright: f64, coly: i64, mut ybottom: f64, mut ytop: f64, garnish: bool) -> R<()> {
    let parmx = &me.parameters.at[u(colx)];
    let parmy = &me.parameters.at[u(coly)];
    if xleft == xright {
        xleft = parmx.minimum;
        xright = parmx.maximum;
    }
    if ybottom == ytop {
        ybottom = parmy.minimum;
        ytop = parmy.maximum;
    }
    let mut intercept = me.intercept;
    for iparm in 1..=me.parameters.at.len() as i64 {
        if iparm != colx && iparm != coly {
            let parm = &me.parameters.at[u(iparm)];
            intercept = fma(parm.value, 0.5 * (parm.minimum + parm.maximum), intercept);
        }
    }
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(xleft, xright, ybottom, ytop)?;
    let xbottom = fma(parmy.value, ybottom, intercept) / -parmx.value;
    let xtop = fma(parmy.value, ytop, intercept) / -parmx.value;
    let yleft = fma(parmx.value, xleft, intercept) / -parmy.value;
    let yright = fma(parmx.value, xright, intercept) / -parmy.value;
    let xmin = min(xleft, xright);
    let xmax = max(xleft, xright);
    let ymin = min(ybottom, ytop);
    let ymax = max(ybottom, ytop);
    if xbottom >= xmin && xbottom <= xmax {
        if xtop >= xmin && xtop <= xmax {
            graphics.Graphics_line(xbottom, ybottom, xtop, ytop);
        } else if yleft >= ymin && yleft <= ymax {
            graphics.Graphics_line(xbottom, ybottom, xleft, yleft);
        } else if yright >= ymin && yright <= ymax {
            graphics.Graphics_line(xbottom, ybottom, xright, yright);
        }
    } else if yleft >= ymin && yleft <= ymax {
        if yright >= ymin && yright <= ymax {
            graphics.Graphics_line(xleft, yleft, xright, yright);
        } else if xtop >= xmin && xtop <= xmax {
            graphics.Graphics_line(xleft, yleft, xtop, ytop);
        }
    } else if xtop >= xmin && xtop <= xmax {
        if yright >= ymin && yright <= ymax {
            graphics.Graphics_line(xtop, ytop, xright, yright);
        }
    }
    graphics.Graphics_unsetInner();
    if garnish {
        graphics.Graphics_drawInnerBox();
        graphics.Graphics_textBottom(true, s(&parmx.label));
        graphics.Graphics_marksBottom(2, true, true, false);
        graphics.Graphics_textLeft(true, s(&parmy.label));
        graphics.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
