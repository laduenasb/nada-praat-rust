// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Artword.cpp. Copyright (C) 1992-2009,2011,2015-2018,2020 Paul Boersma
use crate::comun::*;

pub fn Artword_draw(me: &Artword, g: &mut Graphics, muscle: kArt_muscle, garnish: bool) -> R<()> {
    let numberOfTargets = me.data[muscle.0 as usize].numberOfTargets as i64;
    if numberOfTargets > 0 {
        let mut x = vec![0.0; (numberOfTargets) as usize];
        let mut y = vec![0.0; (numberOfTargets) as usize];
        g.Graphics_setInner();
        g.Graphics_setWindow(0.0, me.totalTime, -1.0, 1.0)?;
        for i in 1..=numberOfTargets {
            x[u(i)] = me.data[muscle.0 as usize].times[u(i)];
            y[u(i)] = me.data[muscle.0 as usize].targets[u(i)];
        }
        g.Graphics_polyline((numberOfTargets) as usize, &x, &y)?;
        g.Graphics_unsetInner();
    }
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(3, true, true, true);
        g.Graphics_textTop(false, &format!("{}", muscle.text()));
        g.Graphics_textBottom(true, "Time (s)");
    }
    Ok(())
}
