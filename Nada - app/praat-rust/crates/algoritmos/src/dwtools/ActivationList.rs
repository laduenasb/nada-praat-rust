// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/ActivationList.cpp (David Weenink 1993-2018).
use crate::comun::*;
use praat_objetos::clases::{ActivationList, Matrix};

pub fn _ActivationList_checkElements(me: &ActivationList) -> bool { !me.z.cells.iter().any(|x| *x < 0.0 || *x > 1.0) }
pub fn ActivationList_create(ny: integer, nx: integer) -> ActivationList { ActivationList { base: crate::fon::Matrix_create(1.0, nx as f64, nx, 1.0, 1.0, 1.0, ny as f64, ny, 1.0, 1.0) } }
pub fn Matrix_to_ActivationList(me: &Matrix) -> ActivationList { let mut thee = ActivationList_create(me.ny, me.nx); thee.z = me.z.clone(); thee }
pub fn ActivationList_to_Matrix(me: &ActivationList) -> Matrix { copia(&me.base) }
