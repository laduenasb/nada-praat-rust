// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/OptimalCeilingTier.cpp. Copyright (C) 2015 David Weenink
use crate::comun::*;

pub fn OptimalCeilingTier_draw(me: &OptimalCeilingTier, g: &mut Graphics, tmin: f64, tmax: f64, ymin: f64, ymax: f64, method: &str, garnish: bool) -> R<()> {
    RealTier_draw(me, g, tmin, tmax, ymin, ymax, garnish, method, Some("Sound pressure (Pa)"))?;
    Ok(())
}
