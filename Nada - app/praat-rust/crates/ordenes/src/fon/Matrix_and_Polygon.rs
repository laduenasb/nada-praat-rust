// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Matrix_and_Polygon.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Matrix_to_Polygon(me: &Matrix) -> R<Polygon> {
    (|| -> R<Polygon> {
        if !(me.nx == 2 || me.ny == 2) { return throw("The Matrix should have exactly 2 rows or columns."); }
        let mut thee: Polygon = Default::default();
        if me.ny == 2 {
            thee = Polygon_create(me.nx)?;
            asigna(&mut thee.x, me.z.row(1 as usize));
            asigna(&mut thee.y, me.z.row(2 as usize));
        } else {
            thee = Polygon_create(me.ny)?;
            asigna(&mut thee.x, &columna(&me.z, 1 as usize).vec());
            asigna(&mut thee.y, &columna(&me.z, 2 as usize).vec());
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Polygon.", messageName(me)))
}
pub fn Polygon_to_Matrix(me: &Polygon) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_create(1.0, me.numberOfPoints as f64, me.numberOfPoints, 1.0, 1.0, 1.0, 2.0, 2, 1.0, 1.0)?;
        asigna(thee.z.row_mut(1 as usize), &me.x);
        asigna(thee.z.row_mut(2 as usize), &me.y);
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}

