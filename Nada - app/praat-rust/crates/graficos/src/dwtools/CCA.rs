// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/CCA.cpp. Copyright (C) 1993-2020 David Weenink
use crate::comun::*;

pub fn CCA_drawEigenvector(me: &CCA, g: &mut Graphics, x_or_y: i64, ivec: i64, first: i64, last: i64, ymin: f64, ymax: f64, weigh: i64, size_mm: f64, mark: &str, connect: i64, garnish: bool) -> R<()> {
    let mut e = me.x.as_ref().unwrap();
    let mut labels = me.xLabels.as_ref().unwrap();
    if x_or_y == 1 {
        e = me.y.as_ref().unwrap();
        labels = me.yLabels.as_ref().unwrap();
    }
    Eigen_drawEigenvector(e, g, ivec, first, last, ymin, ymax, weigh != 0, size_mm, mark, connect != 0, Some(&labels.strings), garnish)?;
    Ok(())
}
