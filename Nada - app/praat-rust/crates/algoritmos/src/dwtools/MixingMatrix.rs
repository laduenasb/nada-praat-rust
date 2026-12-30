// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MixingMatrix.cpp. Copyright (C) 2010-2017 David Weenink
use crate::comun::*;
use crate::stat::TableOfReal_init;
use praat_numeros::{splitByWhitespace_STRVEC, NUMrandomGauss, NUMsqrt1_2};
use praat_objetos::clases::MixingMatrix;

pub fn MixingMatrix_create(numberOfOutputChannels: integer, numberOfInputChannels: integer) -> R<MixingMatrix> {
    let mut me = MixingMatrix::default();
    TableOfReal_init(&mut me, numberOfOutputChannels, numberOfInputChannels)
        .context(|| "MixingMatrix not created.".into())?;
    Ok(me)
}

pub fn MixingMatrix_createSimple(numberOfOutputChannels: integer, numberOfInputChannels: integer, elements_string: &str) -> R<MixingMatrix> {
    (|| {
        let elements = splitByWhitespace_STRVEC(elements_string);
        let cells = numberOfInputChannels.checked_mul(numberOfOutputChannels).unwrap_or(-1);
        require(elements.len() as i64 == cells, || format!("The number of mixing coefficients ({}) should equal the number of cells ({cells}) in the mixing matrix.", elements.len()))?;
        let mut me = MixingMatrix_create(numberOfOutputChannels, numberOfInputChannels)?;
        let mut p = interprete_local();
        let i = p.Interpreter_createFromEnvironment(None)?;
        for (cell, expression) in me.data.cells.iter_mut().zip(elements) {
            *cell = p.Interpreter_numericExpression(&i, &expression)?;
        }
        Ok(me)
    })().context(|| "MixingMatrix not created.".into())
}

pub fn MixingMatrix_setRandomGauss(me: &mut MixingMatrix, mean: f64, stdev: f64) {
    for cell in &mut me.data.cells { *cell = NUMrandomGauss(mean, stdev) }
}
pub fn MixingMatrix_multiplyInputChannel(me: &mut MixingMatrix, inputChannel: integer, value: f64) {
    if (1..=me.numberOfColumns).contains(&inputChannel) {
        for i in 1..=me.numberOfRows as usize { me.data[(i, inputChannel as usize)] *= value }
    }
}
pub fn MixingMatrix_setStandardChannelInterpretation(me: &mut MixingMatrix) {
    let (inputs, outputs) = (me.numberOfColumns as usize, me.numberOfRows as usize);
    let m = &mut me.data;
    m.cells.fill(0.0);
    match (inputs, outputs) {
        (1, 2 | 4) => { m[(1,1)] = 1.0; m[(2,1)] = 1.0; }
        (1, 6) => m[(3,1)] = 1.0,
        (2, 1) => m.cells.fill(0.5),
        (4, 1) => m.cells.fill(0.25),
        // Praat escribe las cuatro entradas en la primera fila.
        (4, 2) => for j in 1..=4 { m[(1,j)] = 0.5; },
        (4, 6) => for ij in [(1,1),(2,2),(5,3),(6,4)] { m[ij] = 1.0; },
        (6, 1) => {
            m[(1,3)] = 1.0;
            for j in [1,2,5,6] { m[(1,j)] = 0.5; }
        }
        (6, 2) => {
            for i in 1..=2 {
                m[(i,i)] = 1.0;
                m[(i,i+2)] = 0.5;
                m[(i,i+4)] = 0.5;
            }
        }
        (6, 4) => {
            for ij in [(1,1),(2,2),(3,5),(4,6)] { m[ij] = 1.0; }
            for i in 1..=2 { m[(i,3)] = NUMsqrt1_2; }
        }
        _ => for i in 1..=inputs.min(outputs) { m[(i,i)] = 1.0; },
    }
}

pub fn MixingMatrix_muteAndActivateChannels(me: &mut MixingMatrix, muteChannels: &[bool]) -> R<()> {
    require(muteChannels.len() == me.numberOfColumns as usize, || "Wrong number of channels.".into())?;
    let active = muteChannels.iter().filter(|&&mute| !mute).count();
    let coefficient = if active > 0 { 1.0 / active as f64 } else { 0.0 };
    for (j, &mute) in muteChannels.iter().enumerate() {
        for i in 1..=me.numberOfRows as usize {
            me.data[(i,j+1)] = if mute { 0.0 } else { coefficient };
        }
    }
    Ok(())
}
