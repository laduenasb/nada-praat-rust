// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Matrix.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Matrix_init(me: &mut Matrix, xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64, ymin: f64, ymax: f64, ny: i64, dy: f64, y1: f64) -> R<()> {
    Sampled_init(me, xmin, xmax, nx, dx, x1);
    me.ymin = ymin;
    me.ymax = ymax;
    me.ny = ny;
    me.dy = dy;
    me.y1 = y1;
    hay_sitio(me.ny.saturating_mul(me.nx))?;
    me.z = MAT::zero((me.ny) as usize, (me.nx) as usize);
    Ok(())
}
pub fn Matrix_create(xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64, ymin: f64, ymax: f64, ny: i64, dy: f64, y1: f64) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut me = Matrix::default();
        Matrix_init(&mut me, xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1)?;
        Ok(me)
    })().context(|| "Matrix object not created.".into())
}
pub fn Matrix_createSimple(numberOfRows: i64, numberOfColumns: i64) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut me = Matrix::default();
        Matrix_init(&mut me, 0.5, numberOfColumns as f64 + 0.5, numberOfColumns, 1.0, 1.0, 0.5, numberOfRows as f64 + 0.5, numberOfRows, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Matrix object not created.".into())
}
pub fn Matrix_xToLowColumn(me: &Matrix, x: f64) -> R<i64> {
    Ok(Melder_ifloor(Matrix_xToColumn(me, x))?)
}
pub fn Matrix_xToHighColumn(me: &Matrix, x: f64) -> R<i64> {
    Ok(Melder_iceiling(Matrix_xToColumn(me, x))?)
}
pub fn Matrix_xToNearestColumn(me: &Matrix, x: f64) -> R<i64> {
    Ok(Melder_iround(Matrix_xToColumn(me, x))?)
}
pub fn Matrix_yToLowRow(me: &Matrix, y: f64) -> R<i64> {
    Ok(Melder_ifloor(Matrix_yToRow(me, y))?)
}
pub fn Matrix_yToHighRow(me: &Matrix, y: f64) -> R<i64> {
    Ok(Melder_iceiling(Matrix_yToRow(me, y))?)
}
pub fn Matrix_yToNearestRow(me: &Matrix, y: f64) -> R<i64> {
    Ok(Melder_iround(Matrix_yToRow(me, y))?)
}
pub fn Matrix_getWindowSamplesX(me: &Matrix, xmin: f64, xmax: f64, ixmin: &mut i64, ixmax: &mut i64) -> R<i64> {
    *ixmin = 1 + Melder_iceiling((xmin - me.x1) / me.dx)?;
    *ixmax = 1 + Melder_ifloor((xmax - me.x1) / me.dx)?;
    if *ixmin < 1 {
        *ixmin = 1;
    }
    if *ixmax > me.nx {
        *ixmax = me.nx;
    }
    if *ixmin > *ixmax {
        return Ok(0);
    }
    Ok(*ixmax - *ixmin + 1)
}
pub fn Matrix_getWindowSamplesY(me: &Matrix, ymin: f64, ymax: f64, iymin: &mut i64, iymax: &mut i64) -> R<i64> {
    *iymin = 1 + Melder_iceiling((ymin - me.y1) / me.dy)?;
    *iymax = 1 + Melder_ifloor((ymax - me.y1) / me.dy)?;
    if *iymin < 1 {
        *iymin = 1;
    }
    if *iymax > me.ny {
        *iymax = me.ny;
    }
    if *iymin > *iymax {
        return Ok(0);
    }
    Ok(*iymax - *iymin + 1)
}
pub fn Matrix_getWindowExtrema(me: &Matrix, mut ixmin: i64, mut ixmax: i64, mut iymin: i64, mut iymax: i64, minimum: &mut f64, maximum: &mut f64) -> i64 {
    if ixmin == 0 {
        ixmin = 1;
    }
    if ixmax == 0 {
        ixmax = me.nx;
    }
    if iymin == 0 {
        iymin = 1;
    }
    if iymax == 0 {
        iymax = me.ny;
    }
    if ixmin > ixmax || iymin > iymax {
        return 0;
    }
    let mut extrema: MelderExtremaWithInit = Default::default();
    for iy in iymin..=iymax {
        for ix in ixmin..=ixmax {
            extrema.update(me.z[p(iy, ix)]);
        }
    }
    *minimum = extrema.min;
    *maximum = extrema.max;
    (ixmax - ixmin + 1) * (iymax - iymin + 1)
}
pub fn Matrix_getValueAtXY(me: &Matrix, x: f64, y: f64) -> R<f64> {
    let row_real = (y - me.y1) / me.dy + 1.0;
    let col_real = (x - me.x1) / me.dx + 1.0;
    if row_real < 0.5 || row_real > me.ny as f64 + 0.5 {
        return Ok(undefined);
    }
    if col_real < 0.5 || col_real > me.nx as f64 + 0.5 {
        return Ok(undefined);
    }
    let mut bottomRow = Melder_ifloor(row_real)?;
    let mut topRow = bottomRow + 1;
    let mut leftCol = Melder_ifloor(col_real)?;
    let mut rightCol = leftCol + 1;
    let drow = row_real - bottomRow as f64;
    let dcol = col_real - leftCol as f64;
    Melder_clipLeft(1, &mut bottomRow);
    Melder_clipRight(&mut topRow, me.ny);
    Melder_clipLeft(1, &mut leftCol);
    Melder_clipRight(&mut rightCol, me.nx);
    Ok(fma(drow * dcol, me.z[p(topRow, rightCol)], fma((1.0 - drow) * dcol, me.z[p(bottomRow, rightCol)], fma((1.0 - drow) * (1.0 - dcol), me.z[p(bottomRow, leftCol)], drow * (1.0 - dcol) * me.z[p(topRow, leftCol)]))))
}
pub fn Matrix_getSum(me: &Matrix) -> f64 {
    NUMsum_MAT(&me.z)
}
pub fn Matrix_getNorm(me: &Matrix) -> f64 {
    NUMnorm_MAT(&me.z, 2.0)
}
// REVISAR: campo .static_cast_move; campo .z; función Thing_newFromClass; instrucción: esperaba ) y hay: static_cast_move < structMatrix > ( ) ; Matrix_init ( him . get ( ); nombre ); nombre him; nombre structMatrix
pub fn Matrix_appendRows(me: &Matrix, thee: &Matrix, nuevo: impl Fn() -> Matrix) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut him = nuevo();
        Matrix_init(&mut him, min(me.xmin, thee.xmin), max(me.xmax, thee.xmax), max(me.nx, thee.nx), me.dx, min(me.x1, thee.x1), me.ymin, me.ymax + (thee.ymax - thee.ymin), me.ny + thee.ny, me.dy, me.y1)?;
        for irow in 1..=me.ny {
            for icol in 1..=me.nx {
                him.z[p(irow, icol)] = me.z[p(irow, icol)];
            }
        }
        for irow in 1..=thee.ny {
            for icol in 1..=thee.nx {
                him.z[p(irow + me.ny, icol)] = thee.z[p(irow, icol)];
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: rows not appended.", messageName(me), messageName(thee)))
}
pub fn isSymmetric(me: &Matrix) -> bool {
    for irow in 1..=me.ny - 1 {
        for icol in irow + 1..=me.nx {
            if me.z[p(irow, icol)] != me.z[p(icol, irow)] {
                return false;
            }
        }
    }
    true
}
// REVISAR: función Eigen_createFromSquareMAT
pub fn Matrix_eigen(me: &Matrix, out_eigenvectors: &mut Matrix, out_eigenvalues: &mut Matrix) -> R<()> {
    (|| -> R<()> {
        if !(me.nx == me.ny) { return throw(format!("The number of rows (here {}) should be equal to the number of columns (here {}).", me.ny, me.nx)); }
        if !(isSymmetric(me)) { return throw("The matrix should be symmetric."); }
        let (vectores, valores) = MAT_getEigenSystemFromSymmetricMatrix(&me.z, false)?;
        let mut eigenvectors = copia(me);
        let mut eigenvalues = Matrix_create(1.0, 1.0, 1, 1.0, 1.0, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        for i in 1..=me.nx {
            eigenvalues.z[p(i, 1)] = valores[u(i)];
            for j in 1..=me.nx {
                eigenvectors.z[p(i, j)] = vectores[p(j, i)];
            }
        }
        *out_eigenvectors = eigenvectors;
        *out_eigenvalues = eigenvalues;
        Ok(())
    })().context(|| format!("{}: eigenstructure not computed.", messageName(&*me)))
}
pub fn Matrix_power(me: &Matrix, power: i64) -> R<Matrix> {
    (|| -> R<Matrix> {
        if !(me.nx == me.ny) { return throw(format!("The number of rows (here {}) should be equal to the number of columns (here {}).", me.ny, me.nx)); }
        let mut thee = copia(me);
        let mut him = copia(me);
        for ipow in 2..=power {
            std::mem::swap(&mut him.z, &mut thee.z);
            for irow in 1..=me.ny {
                for icol in 1..=me.nx {
                    thee.z[p(irow, icol)] = 0.0;
                    for i in 1..=me.nx {
                        thee.z[p(irow, icol)] = fma(him.z[p(irow, i)], me.z[p(i, icol)], thee.z[p(irow, icol)]);
                    }
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: power not computed.", messageName(&*me)))
}
pub fn Matrix_scaleAbsoluteExtremum(me: &mut Matrix, scale: f64) {
    let mut extremum = 0.0;
    for i in 1..=me.ny {
        for j in 1..=me.nx {
            if fabs(me.z[p(i, j)]) > extremum {
                extremum = fabs(me.z[p(i, j)]);
            }
        }
    }
    if extremum != 0.0 {
        let factor = scale / extremum;
        for i in 1..=me.ny {
            for j in 1..=me.nx {
                me.z[p(i, j)] *= factor;
            }
        }
    }
}
pub fn TableOfReal_to_Matrix(me: &TableOfReal) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_createSimple(me.numberOfRows, me.numberOfColumns)?;
        for i in 1..=me.numberOfRows {
            for j in 1..=me.numberOfColumns {
                thee.z[p(i, j)] = me.data[p(i, j)];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(&*me)))
}
// REVISAR: función TableOfReal_create
pub fn Matrix_to_TableOfReal(me: &Matrix) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut thee = TableOfReal_create(me.ny, me.nx)?;
        for i in 1..=me.ny {
            for j in 1..=me.nx {
                thee.data[p(i, j)] = me.z[p(i, j)];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(&*me)))
}
// REVISAR: función Table_numericize_a
pub fn Table_to_Matrix(me: &mut Table) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_createSimple(me.rows.at.len() as i64, me.numberOfColumns)?;
        for icol in 1..=me.numberOfColumns {
            Table_numericize_a(me, icol);
        }
        for irow in 1..=me.rows.at.len() as i64 {
            let row = &me.rows.at[u(irow)];
            for icol in 1..=me.numberOfColumns {
                thee.z[p(irow, icol)] = row.cells[u(icol)].number;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(&*me)))
}

