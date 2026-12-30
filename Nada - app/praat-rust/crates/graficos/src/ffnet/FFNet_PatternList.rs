// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet_PatternList.cpp. Copyright (C) 1997-2019 David Weenink
use crate::comun::*;

pub fn FFNet_PatternList_drawActivation(me: &mut FFNet, pattern: &PatternList, g: &mut Graphics, index: i64) -> R<()> {
    if index < 1 || index > pattern.ny {
        return Ok(());
    }
    alg::FFNet_propagate(me, pattern.z.row(index as usize));
    FFNet_drawActivation(me, g)?;
    Ok(())
}
