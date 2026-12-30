// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Transition.cpp. Copyright (C) 1997-2012,2015-2020,2022,2026 Paul Boersma
use crate::comun::*;

pub fn Transition_drawAsNumbers(me: &Transition, g: &mut Graphics, iformat: i64, precision: i64) -> R<()> {
    let mut maxTextWidth = 0.0;
    let mut maxTextHeight = 0.0;
    g.Graphics_setInner();
    g.Graphics_setWindow(0.5, me.numberOfStates as f64 + 0.5, 0.0, 1.0)?;
    let leftMargin = g.Graphics_dxMMtoWC(1.0);
    let lineSpacing = g.Graphics_dyMMtoWC(1.5 * g.Graphics_inqFontSize() * 25.4 / 72.0);
    g.Graphics_setTextAlignment(H::Centre, V::Bottom);
    for col in 1..=me.numberOfStates {
        if !me.stateLabels.is_empty() && me.stateLabels[u(col)].is_some() && car(s(&me.stateLabels[u(col)]), 0) != '\0' {
            g.Graphics_text(col as f64, 1.0, s(&me.stateLabels[u(col)]));
            if maxTextHeight == 0.0 {
                maxTextHeight = lineSpacing;
            }
        }
    }
    for row in 1..=me.numberOfStates {
        let y = fma(-lineSpacing, ((row - 1) as f64 + 0.7), 1.0);
        g.Graphics_setTextAlignment(H::Right, V::Half);
        if !me.stateLabels.is_empty() && me.stateLabels[u(row)].is_some() {
            let textWidth = g.Graphics_textWidth(s(&me.stateLabels[u(row)]))?;
            if textWidth > maxTextWidth {
                maxTextWidth = textWidth;
            }
            g.Graphics_text(0.5 - leftMargin, y, s(&me.stateLabels[u(row)]));
        }
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        for col in 1..=me.numberOfStates {
            let mut text = String::new();
            print4(&mut text, me.data[p(row, col)], iformat, 0, precision);
            g.Graphics_text(col as f64, y, &format!("{}", text));
        }
    }
    if maxTextWidth != 0.0 {
        g.Graphics_line(0.5 - maxTextWidth - leftMargin, 1.0, me.numberOfStates as f64 + 0.5, 1.0);
    }
    if maxTextHeight != 0.0 {
        g.Graphics_line(0.5, 1.0 + maxTextHeight, 0.5, fma(-lineSpacing, (me.numberOfStates as f64 + 0.2), 1.0));
    }
    g.Graphics_unsetInner();
    Ok(())
}
