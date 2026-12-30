// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Transition.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Transition_init(me: &mut Transition, numberOfStates: i64) -> R<()> {
    if numberOfStates < 1 {
        return throw("Cannot create empty matrix.");
    }
    me.numberOfStates = numberOfStates;
    me.stateLabels = vec![None; (numberOfStates) as usize];
    me.data = MAT::zero((me.numberOfStates) as usize, (me.numberOfStates) as usize);
    Ok(())
}
pub fn Transition_create(numberOfStates: i64) -> R<Transition> {
    (|| -> R<Transition> {
        let mut me = Transition::default();
        Transition_init(&mut me, numberOfStates)?;
        Ok(me)
    })().context(|| "Transition not created.".into())
}
// REVISAR: función round
pub fn NUMrationalize(x: f64, numerator: &mut i64, denominator: &mut i64) {
    let epsilon = 1e-6;
    *numerator = 1;
    *denominator = 1;
    while *denominator <= 100000 {
        let numerator_d = x * *denominator as f64;
        let rounded = round(numerator_d);
        if fabs(rounded - numerator_d) < epsilon {
            *numerator = rounded as i64;
            return;
        }
        (*denominator) += 1;
    }
    *denominator = 0;
}
// REVISAR: función Melder8_integer; función snprintf; instrucción: esperaba ; y hay: { char formatString [ 40 ] ; if ( iformat; nombre char; nombre formatString
pub fn Transition_transpose(me: &mut Transition) {
    for i in 1..me.numberOfStates {
        for j in i + 1..=me.numberOfStates {
            let temp = me.data[p(i, j)];
            me.data[p(i, j)] = me.data[p(j, i)];
            me.data[p(j, i)] = temp;
        }
    }
}
// REVISAR: función Eigen_createFromSquareMAT
pub fn Transition_eigen(me: &Transition, out_eigenvectors: &mut Matrix, out_eigenvalues: &mut Matrix) -> R<()> {
    // En Praat se traspone la matriz antes y después; los autovectores salen por filas y en orden decreciente.
    let n = me.numberOfStates;
    (|| -> R<()> {
        let mut data = me.data.clone();
        for i in 1..=n { for j in 1..=n { data[p(i, j)] = me.data[p(j, i)]; } }
        let (vectores, valores) = MAT_getEigenSystemFromSymmetricMatrix(&data, false)?;
        let mut eigenvectors = Matrix_createSimple(n, n)?;
        let mut eigenvalues = Matrix_createSimple(n, 1)?;
        for i in 1..=n {
            eigenvalues.z[p(i, 1)] = valores[u(i)];
            for j in 1..=n { eigenvectors.z[p(i, j)] = vectores[p(j, i)]; }
        }
        *out_eigenvectors = eigenvectors;
        *out_eigenvalues = eigenvalues;
        Ok(())
    })().context(|| format!("{}: eigenvectors not computed.", messageName(me)))
}
pub fn Transition_power(me: &Transition, power: i64) -> R<Transition> {
    (|| -> R<Transition> {
        let mut thee = copia(me);
        let mut him = copia(me);
        for ipow in 2..=power {
            std::mem::swap(&mut him.data.cells, &mut thee.data.cells);
            for irow in 1..=me.numberOfStates {
                for icol in 1..=me.numberOfStates {
                    thee.data[p(irow, icol)] = 0.0;
                    for i in 1..=me.numberOfStates {
                        thee.data[p(irow, icol)] = fma(him.data[p(irow, i)], me.data[p(i, icol)], thee.data[p(irow, icol)]);
                    }
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: power not computed.", messageName(me)))
}
pub fn Transition_to_Matrix(me: &Transition) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_createSimple(me.numberOfStates, me.numberOfStates)?;
        for i in 1..=me.numberOfStates {
            for j in 1..=me.numberOfStates {
                thee.z[p(i, j)] = me.data[p(i, j)];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
pub fn Matrix_to_Transition(me: &Matrix) -> R<Transition> {
    (|| -> R<Transition> {
        if me.nx != me.ny {
            return throw("Matrix should be square.");
        }
        let mut thee = Transition_create(me.nx)?;
        for i in 1..=me.nx {
            for j in 1..=me.nx {
                thee.data[p(i, j)] = me.z[p(i, j)];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Transition.", messageName(me)))
}

