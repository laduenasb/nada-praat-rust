// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Proximity.cpp (David Weenink 1993-2020).
use crate::comun::*;
use crate::dwsys::Eigen::Eigen_createFromSquareMAT;
use crate::dwtools::{Configuration::*, Distance::*, Proximity_and_Distance::*, TableOfReal_extensions::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::{clases::{Dissimilarity, Proximity, Similarity}, enums::kMAT_TYPE};

pub fn Proximity_create(numberOfPoints: integer) -> R<Proximity> {
    let mut me = Proximity::default();
    TableOfReal_init(&mut me, numberOfPoints, numberOfPoints)?;
    TableOfReal_setSequentialRowLabels(&mut me, 0, 0, "", 1, 1)?;
    TableOfReal_setSequentialColumnLabels(&mut me, 0, 0, "", 1, 1)?;
    Ok(me)
}
pub fn Dissimilarity_create(numberOfPoints: integer) -> R<Dissimilarity> { Ok(Dissimilarity { base: Proximity_create(numberOfPoints).context(|| "Dissimilarity not created.".into())? }) }
pub fn Similarity_create(numberOfPoints: integer) -> R<Similarity> { Ok(Similarity { base: Proximity_create(numberOfPoints).context(|| "Similarity not created.".into())? }) }
pub fn Dissimilarity_createLetterRExample(noiseStd: f64) -> R<Dissimilarity> {
    (|| {
        let mut me = Distance_to_Dissimilarity(&Configuration_to_Distance(&Configuration_createLetterRExample(1)?)?)?;
        me.name = Some("R".into());
        for i in 1..me.data.nrow {
            for j in i + 1..=me.data.nrow {
                let dis = me.data[(i, j)];
                let v = dis.mul_add(dis, 5.0) + NUMrandomUniform(0.0, noiseStd);
                me.data[(i, j)] = v;
                me.data[(j, i)] = v;
            }
        }
        Ok(me)
    })().context(|| "Dissimilarity for letter R example not created.".into())
}
pub fn Dissimilarity_getAdditiveConstant(me: &Dissimilarity) -> R<f64> {
    (|| {
        let n = me.data.nrow;
        require(n > 0, || "Matrix part should not be empty.".into())?;
        require((1..n).all(|i| (i + 1..=n).all(|j| !(me.data[(i, j)] < 0.0))), || "Dissimilarities should not be negative.".into())?;
        let (mut wd, mut wdsqrt) = (MAT::zero(n, n), MAT::zero(n, n));
        for i in 1..n {
            for j in i + 1..=n {
                let proximity = (me.data[(i, j)] + me.data[(j, i)]) / 2.0;
                let (a, b) = (-proximity / 2.0, -proximity * proximity / 2.0);
                wdsqrt[(i, j)] = a; wdsqrt[(j, i)] = a;
                wd[(i, j)] = b; wd[(j, i)] = b;
            }
        }
        doubleCentre_MAT_inout(&mut wdsqrt);
        doubleCentre_MAT_inout(&mut wd);
        if Eigen_createFromSquareMAT(&wd, kMAT_TYPE::SYMMETRIC, 0, false)?.eigenvalues[n - 1] >= 0.0 { return Ok(0.0) }
        // Constante aditiva: el mayor valor propio real de la matriz de Cailliez.
        let mut b = MAT::zero(2 * n, 2 * n);
        for i in 1..=n {
            b[(n + i, i)] = -1.0;
            for j in 1..=n { b[(i, n + j)] = 2.0 * wd[(i, j)]; b[(n + i, n + j)] = -4.0 * wdsqrt[(i, j)] }
        }
        let eigen = Eigen_createFromSquareMAT(&b, kMAT_TYPE::GENERAL, 0, false)?;
        let mut mayor = 0.0;
        for (x, im) in eigen.eigenvalues.iter().zip(&eigen.eigenvalues_im) { if *im == 0.0 && *x > mayor { mayor = *x } }
        Ok(mayor)
    })().context(|| "Additive constant not calculated.".into())
}
