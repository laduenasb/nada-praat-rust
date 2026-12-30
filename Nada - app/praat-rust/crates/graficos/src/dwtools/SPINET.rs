// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SPINET.cpp. Copyright (C) 1993-2020 David Weenink, 2015 Paul Boersma
use crate::comun::*;

pub fn SPINET_spectralRepresentation(me: &SPINET, g: &mut Graphics, fromTime: f64, toTime: f64, fromErb: f64, toErb: f64, minimum: f64, maximum: f64, enhanced: bool, garnish: bool) -> R<()> {
    let mut thee = alg::Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
    thee.z = if enhanced { me.s.clone() } else { me.y.clone() };
    Matrix_paintCells(&thee, g, fromTime, toTime, fromErb, toErb, minimum, maximum)?;
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textLeft(true, "Frequency (ERB)");
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textTop(false, if enhanced { "Cooperative interaction output" } else { "Gammatone filterbank output" });
    }
    Ok(())
}
pub fn SPINET_drawSpectrum(me: &SPINET, g: &mut Graphics, time: f64, mut fromErb: f64, mut toErb: f64, mut minimum: f64, mut maximum: f64, enhanced: bool, garnish: bool) -> R<()> {
    let icol = Sampled_xToLowIndex(me, time)?;
    if icol < 1 || icol > me.nx {
        return Ok(());
    }
    if toErb <= fromErb {
        fromErb = me.ymin;
        toErb = me.ymax;
    }
    let mut ifmin = 0;
    let mut ifmax = 0;
    SampledXY_getWindowSamplesY(me, fromErb, toErb, &mut ifmin, &mut ifmax);
    let mut spec = column_VEC((if enhanced { &me.s } else { &me.y }), icol);
    if maximum <= minimum {
        NUMextrema_u_out(part(&spec, ifmin, ifmax), &mut minimum, &mut maximum);
    }
    if isundef(minimum) || isundef(maximum) {
        return Ok(());
    }
    if maximum <= minimum {
        minimum -= 1.0;
        maximum += 1.0;
    }
    VECclip_inplace(minimum, part_mut(&mut spec, ifmin, ifmax), maximum);
    g.Graphics_setInner();
    g.Graphics_setWindow(fromErb, toErb, minimum, maximum)?;
    g.Graphics_function(&spec, (ifmin) as usize, (ifmax) as usize, SampledXY_indexToY(me, ifmin), SampledXY_indexToY(me, ifmax))?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Frequency (ERB)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textLeft(true, "strength");
        g.Graphics_marksLeft(2, true, true, false);
    }
    Ok(())
}
