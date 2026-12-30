// SPDX-License-Identifier: GPL-3.0-or-later
//! FFNet/FFNet_Matrix.cpp (David Weenink 1994-2017).
use crate::comun::*;
use crate::ffnet::FFNet::*;
use crate::fon::Matrix_create;
use praat_objetos::clases::{FFNet, Matrix};

pub fn FFNet_weightsToMatrix(me: &FFNet, layer: integer, deltaWeights: bool) -> R<Matrix> {
    require(layer > 0 && layer <= me.numberOfLayers, || format!("Layer should be in [1, {}].", me.numberOfLayers)).context(|| format!("{}: no Matrix created.", messageName(me)))?;
    let (n, previa) = (FFNet_getNumberOfUnitsInLayer(me, layer), FFNet_getNumberOfUnitsInLayer(me, layer - 1));
    let mut thee = Matrix_create(0.5, n as f64 + 0.5, n, 1.0, 1.0, 0.5, (previa + 1) as f64 + 0.5, previa + 1, 1.0, 1.0);
    let (nodo, w) = (primer_nodo(me, layer), if deltaWeights { &me.dwi } else { &me.w });
    for i in 0..n as usize { let k = me.wFirst[nodo + i] as usize - 1; for j in 0..=previa as usize { thee.z[(j + 1, i + 1)] = w[k + j] } }
    Ok(thee)
}
pub fn FFNet_weightsFromMatrix(me: &FFNet, him: &Matrix, layer: integer) -> R<FFNet> {
    (|| {
        require(layer > 0 && layer <= me.numberOfLayers, || format!("Layer should be in [1, {}].", me.numberOfLayers))?;
        let (n, nunits) = (FFNet_getNumberOfUnitsInLayer(me, layer), FFNet_getNumberOfUnitsInLayer(me, layer - 1) + 1);
        require(n == him.nx, || format!("The number of columns ({}) should equal the number of units ({n}) in layer {layer}.", him.nx))?;
        require(nunits == him.ny, || format!("The number of rows ({})  should equal the number of units ({nunits}) in layer {}.", him.ny, layer - 1))?;
        let mut thee = copia(me);
        let nodo = primer_nodo(me, layer);
        for i in 0..n as usize { let k = me.wFirst[nodo + i] as usize - 1; for j in 0..nunits as usize { thee.w[k + j] = him.z[(j + 1, i + 1)] } }
        Ok(thee)
    })().context(|| format!("{}: no FFNet created.", messageName(me)))
}
