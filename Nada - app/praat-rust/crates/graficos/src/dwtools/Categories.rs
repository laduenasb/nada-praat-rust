// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Categories.cpp. Copyright (C) 1993-2018 David Weenink, 2015,2017,2018 Paul Boersma
use crate::comun::*;

pub fn Categories_drawItem(me: &Categories, g: &mut Graphics, position: i64, xWC: f64, yWC: f64) {
    if position < 1 || position > me.items.len() as i64 {
        return;
    }
    let item = como::<SimpleString>(&*me.items[u(position)]);
    g.Graphics_text(xWC, yWC, s(&item.string));
}
