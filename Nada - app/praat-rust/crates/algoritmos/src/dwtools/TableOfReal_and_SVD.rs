// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TableOfReal_and_SVD.cpp, dwtools/Eigen_and_TableOfReal.cpp y SVD_to_Matrix de dwtools/Matrix_extensions.cpp (David Weenink 1993-2024).
use crate::comun::*;
use crate::dwsys::{Eigen::*, SVD::*};
use crate::stat::*;
use praat_numeros::svd::SVD_synthesize;
use praat_objetos::clases::{Eigen, Matrix, TableOfReal, GSVD, SVD};

pub fn SVD_to_TableOfReal(me: &SVD, from: integer, to: integer) -> R<TableOfReal> { SVD_synthesize(&numerica(me), from, to).and_then(TableOfReal_deMAT).context(|| format!("{}: no TableOfReal synthesized.", messageName(me))) }
pub fn SVD_to_Matrix(me: &SVD, from: integer, to: integer) -> R<Matrix> {
    let z = SVD_synthesize(&numerica(me), from, to).context(|| format!("{}: no Matrix created.", messageName(me)))?;
    let mut t = crate::fon::Matrix_createSimple(z.nrow as integer, z.ncol as integer);
    t.z = z;
    Ok(t)
}
pub fn TableOfReal_to_SVD(me: &TableOfReal) -> R<SVD> { SVD_createFromGeneralMatrix(&me.data).context(|| format!("{}: no SVD created.", messageName(me))) }
pub fn SVD_extractLeftSingularVectors(me: &SVD) -> R<TableOfReal> { TableOfReal_deMAT(me.u.clone()) }
pub fn SVD_extractRightSingularVectors(me: &SVD) -> R<TableOfReal> { TableOfReal_deMAT(me.v.clone()) }
pub fn SVD_extractSingularValues(me: &SVD) -> R<TableOfReal> { TableOfReal_deMAT(MAT { nrow: 1, ncol: me.d.len(), cells: me.d.clone() }) }
fn columnas_iguales(me: &TableOfReal, thee: &TableOfReal) -> R<()> { require(me.numberOfColumns == thee.numberOfColumns, || "Both tables should have the same number of columns.".into()) }
pub fn TablesOfReal_to_GSVD(me: &TableOfReal, thee: &TableOfReal) -> R<GSVD> {
    columnas_iguales(me, thee).and_then(|_| GSVD_create(&me.data, &thee.data)).context(|| "GSVD not constructed from TablesOfReal.".into())
}
pub fn TablesOfReal_to_Eigen_gsvd(me: &TableOfReal, thee: &TableOfReal) -> R<Eigen> {
    let mut him = Eigen::default();
    columnas_iguales(me, thee).and_then(|_| Eigen_initFromSquareRootPair(&mut him, &me.data, &thee.data)).context(|| format!("{}: Eigen not created.", messageName(me)))?;
    Ok(him)
}
