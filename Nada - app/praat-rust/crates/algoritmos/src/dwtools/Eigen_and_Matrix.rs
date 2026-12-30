// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Eigen_and_Matrix.cpp y las funciones con Eigen de dwtools/Matrix_extensions.cpp (David Weenink 1993-2024).
use crate::comun::*;
use crate::dwsys::Eigen::*;
use crate::fon::*;
use praat_numeros::{mul_MAT, num2::*, transpose_MAT, NUMisSymmetric};
use praat_objetos::{clases::{Eigen, Matrix}, enums::kMAT_TYPE};

pub fn Eigen_extractEigenvector(me: &Eigen, index: integer, mut numberOfRows: integer, mut numberOfColumns: integer) -> R<Matrix> {
    if numberOfRows == 0 && numberOfColumns == 0 { numberOfRows = 1; numberOfColumns = me.dimension }
    require(numberOfRows * numberOfColumns == me.dimension, || "The number of rows times the number of columns should be equal to the dimension of the eigenvectors.".into()).context(|| format!("{}No eigenvector extracted.", messageName(me)))?;
    let mut thee = Matrix_createSimple(numberOfRows, numberOfColumns);
    thee.z.cells.copy_from_slice(me.eigenvectors.row(index as usize));
    Ok(thee)
}
fn dimensiones(me: &Eigen, thee: &Matrix, n: integer, texto: String) -> R<integer> {
    require(thee.nx == me.dimension, || format!("{texto} should equal the size of the eigenvectors ({}).", me.dimension))
        .context(|| format!("Projection Matrix from {} and {} not created.", messageName(me), messageName(thee)))?;
    Ok(if n <= 0 || n > me.numberOfEigenvalues { me.numberOfEigenvalues } else { n })
}
pub fn Eigen_Matrix_to_Matrix_projectRows(me: &Eigen, thee: &Matrix, n: integer) -> R<Matrix> {
    let n = dimensiones(me, thee, n, format!("The number of columns ({})", thee.nx))?;
    let mut him = Matrix_create(0.5, 0.5 + n as f64, n, 1.0, 1.0, thee.ymin, thee.ymax, thee.ny, thee.dy, thee.y1);
    him.z = mul_MAT(&thee.z, &transpose_MAT(&banda(&me.eigenvectors, 1, n)));
    Ok(him)
}
/// Praat comprueba el número de columnas, aunque proyecta las columnas (de `ny` valores) y rellena un Matrix de `n` filas.
pub fn Eigen_Matrix_to_Matrix_projectColumns(me: &Eigen, thee: &Matrix, n: integer) -> R<Matrix> {
    let n = dimensiones(me, thee, n, format!("The number of rows ({})", thee.ny))?;
    if thee.ny != me.dimension { return throw("Eigen: las columnas no tienen la dimensión de los vectores propios (Praat se detiene aquí).") }
    let mut him = Matrix_create(thee.xmin, thee.xmax, thee.nx, thee.dx, thee.x1, 0.5, 0.5 + n as f64, n, 1.0, 1.0);
    him.z = MATprojectColumnsOnEigenspace(&thee.z, &banda(&me.eigenvectors, 1, n));
    Ok(him)
}
pub fn Matrix_to_Eigen(me: &Matrix) -> R<Eigen> {
    (|| {
        require(me.nx == me.ny, || "The Matrix should be square.".into())?;
        require(NUMisSymmetric(&me.z), || "The Matrix should be symmetric.".into())?;
        Eigen_createFromSquareMAT(&me.z, kMAT_TYPE::SYMMETRIC, me.nx, false)
    })().context(|| "Cannot create Eigen from Matrix.".into())
}
pub fn Matrix_to_Eigen_special(me: &Matrix, matType: kMAT_TYPE, mut numberOfEigenvalues: integer, sortAscending: bool) -> R<Eigen> {
    require(me.nx == me.ny, || "The number of rows and the number of columns should be equal.".into())?;
    if numberOfEigenvalues < 1 || numberOfEigenvalues > me.ny { numberOfEigenvalues = me.ny }
    Eigen_createFromSquareMAT(&me.z, matType, numberOfEigenvalues, sortAscending)
}
