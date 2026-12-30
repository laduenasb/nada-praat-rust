// SPDX-License-Identifier: GPL-3.0-or-later
//! sensors/Electroglottogram.cpp. Copyright (C) 2019-2023 David Weenink
use crate::comun::*;

pub fn Electroglottogram_drawStylized(g: &mut Graphics, marks: bool, levels: bool) -> R<()> {
    g.Graphics_setFontSize(10.0);
    g.Graphics_setInner();
    let xmax = 3.9;
    g.Graphics_setWindow(0.0, xmax, 0.0, 2.0)?;
    let numberOfPoints = 6;
    let x = vec![0.55, 1.0, 1.3, 2.0, 2.75, 3.1];
    let y = vec![0.10, 0.3, 1.8, 1.8, 1.00, 0.1];
    let maximum = y[3];
    let minimum = y[0];
    let range = maximum - minimum;
    let labels = vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string(), "e".to_string(), "f".to_string()];
    let width = g.Graphics_textWidth("a")?;
    let h = 2.0 * width;
    let dx = vec![0.0, -width, width, -0.5 * width, 0.5 * width, 0.5 * width];
    let dy = vec![h, h, -h, -h, h, h];
    let mut tx: Vec<f64> = vec![Default::default(); (numberOfPoints) as usize];
    let mut ty: Vec<f64> = vec![Default::default(); (numberOfPoints) as usize];
    for i in 0..numberOfPoints {
        tx[i] = x[i] + dx[i];
        ty[i] = y[i] + dy[i];
    }
    let lineWidth = g.Graphics_inqLineWidth();
    g.Graphics_setLineWidth(3.0);
    g.Graphics_line(0.2, 0.1, x[0], y[0]);
    for i in 1..numberOfPoints {
        g.Graphics_line(x[i - 1], y[i - 1], x[i], y[i]);
    }
    g.Graphics_line(x[5], y[5], 3.5, 0.1);
    g.Graphics_setLineWidth(lineWidth);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    if marks {
        g.Graphics_setFontSize(12.0);
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        for i in 0..numberOfPoints {
            g.Graphics_text(tx[i], ty[i], &format!("{}", labels[i]));
        }
        g.Graphics_setFontSize(10.0);
    }
    let closingThreshold = 0.3;
    let at03 = fma(closingThreshold, range, minimum);
    let mut a = (y[1] - y[2]) / (x[1] - x[2]);
    let mut b = fma(-a, x[1], y[1]);
    let x1 = (at03 - b) / a;
    a = (y[4] - y[5]) / (x[4] - x[5]);
    b = fma(-a, x[4], y[4]);
    let x2 = (at03 - b) / a;
    g.Graphics_setTextAlignment(H::Left, V::Half);
    if levels {
        g.Graphics_setLineType((2) as i32);
        g.Graphics_doubleArrow(x1, at03, x2, at03);
        let x3 = x[2] + 0.1;
        g.Graphics_doubleArrow(x3, minimum, x3, at03);
        g.Graphics_setLineType((0) as i32);
        g.Graphics_text(x3 + width, 0.5 * at03, "0.3(%%Peak%\\--%%Valley%)");
        g.Graphics_setTextAlignment(H::Centre, V::Bottom);
        g.Graphics_text(0.5 * (x1 + x2), at03, "Closed Glottis Interval");
    }
    g.Graphics_unsetInner();
    if levels {
        g.Graphics_markRight(maximum, false, true, true, Some("%Peak"));
        g.Graphics_markRight(minimum, false, true, true, Some("%Valley"));
        g.Graphics_markRight(at03, false, true, false, Some("%%closingThreshold% (0.3)"));
        g.Graphics_markBottom(x1, false, true, true, Some("%t__1_"));
        g.Graphics_markBottom(x2, false, true, true, Some("%t__2_"));
    }
    g.Graphics_textLeft(false, "norm. VFCA");
    g.Graphics_textBottom(true, "norm. cycle progress");
    g.Graphics_drawInnerBox();
    Ok(())
}
pub fn Electroglottogram_drawStylizedLevels(g: &mut Graphics) -> R<()> { Electroglottogram_drawStylized(g, false, true) }
