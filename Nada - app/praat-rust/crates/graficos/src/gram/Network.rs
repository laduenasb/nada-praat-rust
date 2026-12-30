// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/Network.cpp. Copyright (C) 2009,2011-2024 Paul Boersma
use crate::comun::*;

pub fn Network_draw(me: &Network, graphics: &mut Graphics, useColour: bool) -> R<()> {
    let saveLineWidth = graphics.Graphics_inqLineWidth();
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(me.xmin, me.xmax, me.ymin, me.ymax)?;
    if useColour {
        graphics.Graphics_setColour(Melder_SILVER);
        graphics.Graphics_fillRectangle(me.xmin, me.xmax, me.ymin, me.ymax);
    }
    for iconn in 1..=me.numberOfConnections {
        let conn = &me.connections[u(iconn)];
        if fabs(conn.weight) >= 0.01 {
            let nodeFrom = &me.nodes[u(conn.nodeFrom)];
            let nodeTo = &me.nodes[u(conn.nodeTo)];
            graphics.Graphics_setLineWidth(fabs(conn.weight) * 6.0);
            graphics.Graphics_setColour(if conn.weight < 0.0 { (if useColour { Melder_WHITE } else { Melder_SILVER }) } else { Melder_BLACK });
            graphics.Graphics_line(nodeFrom.x, nodeFrom.y, nodeTo.x, nodeTo.y);
        }
    }
    graphics.Graphics_setLineWidth(1.0);
    for inode in 1..=me.numberOfNodes {
        let node = &me.nodes[u(inode)];
        graphics.Graphics_setColour(if useColour { Melder_SILVER } else { Melder_WHITE });
        graphics.Graphics_fillCircle_mm(node.x, node.y, 5.0);
    }
    graphics.Graphics_setColour(Melder_BLACK);
    graphics.Graphics_setLineWidth(2.0);
    for inode in 1..=me.numberOfNodes {
        let node = &me.nodes[u(inode)];
        graphics.Graphics_setLineType((if node.clamped { 0 } else { 1 }) as i32);
        graphics.Graphics_circle_mm(node.x, node.y, 5.2);
    }
    for inode in 1..=me.numberOfNodes {
        let node = &me.nodes[u(inode)];
        let mut activity = fabs(node.activity);
        if activity >= 1.0 {
            activity = sqrt(activity);
        }
        let diameter = activity * 5.0;
        if diameter != 0.0 {
            graphics.Graphics_setColour(if useColour { (if node.activity < 0.0 { Melder_BLUE } else { Melder_RED }) } else { (if node.activity < 0.0 { Melder_SILVER } else { Melder_BLACK }) });
            graphics.Graphics_fillCircle_mm(node.x, node.y, diameter);
        }
    }
    graphics.Graphics_setColour(Melder_BLACK);
    graphics.Graphics_setLineWidth(saveLineWidth);
    graphics.Graphics_setLineType((0) as i32);
    graphics.Graphics_unsetInner();
    Ok(())
}
