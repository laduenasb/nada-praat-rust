// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Matrix_and_PointProcess.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn PointProcess_to_Matrix(me: &PointProcess) -> R<Matrix> {
    (|| -> R<Matrix> {
        if me.nt == 0 {
            return throw("No times in PointProcess.");
        }
        let mut you = Matrix_create(1.0, me.nt as f64, me.nt, 1.0, 1.0, 1.0, 1.0, 1, 1.0, 1.0)?;
        for i in 1..=me.nt {
            you.z[p(1, i)] = me.t[u(i)];
        }
        Ok(you)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
// REVISAR: función Melder_pre
pub fn Matrix_to_PointProcess(me: &Matrix) -> R<PointProcess> {
    (|| -> R<PointProcess> {
        Melder_pre(me.nx > 0);
        Melder_pre(me.ny > 0);
        let mut you = PointProcess_create(me.z[p(1, 1)], me.z[p(1, me.nx)], me.nx)?;
        PointProcess_addPoints(&mut you, &me.z.cells)?;
        you.xmin = you.t[u(1)];
        you.xmax = you.t[u(you.nt)];
        Ok(you)
    })().context(|| format!("{}: not converted to PointProcess.", messageName(me)))
}

