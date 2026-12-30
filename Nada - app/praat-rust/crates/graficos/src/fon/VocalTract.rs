// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/VocalTract.cpp. Copyright (C) 1992-2008,2011,2012,2015-2020,2022,2026 Paul Boersma
use crate::comun::*;

pub fn VocalTract_draw(me: &VocalTract, g: &mut Graphics) -> R<()> {
    Matrix_drawRows(me, g, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)?;
    Ok(())
}
