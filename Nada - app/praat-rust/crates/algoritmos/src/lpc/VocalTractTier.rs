// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/VocalTractTier.cpp (David Weenink 2010-2024). Sin las órdenes de dibujo.
use super::LPC::{LPC_Frame_init, LPC_create};
use crate::comun::*;
use crate::fon2::*;
use praat_numeros::*;
use praat_objetos::clases::{RealTier, VocalTract, VocalTractPoint, VocalTractTier, LPC};

pub fn VocalTractPoint_create(me: &VocalTract, time: f64) -> VocalTractPoint {
    let mut thee = VocalTractPoint::default();
    thee.number = time;
    thee.d_vocalTract = Some(Box::new(copia(me)));
    thee
}
pub fn VocalTractTier_create(fromTime: f64, toTime: f64) -> VocalTractTier { let mut me = VocalTractTier::default(); me.xmin = fromTime; me.xmax = toTime; me }
pub fn VocalTract_to_VocalTractTier(me: &VocalTract, startTime: f64, endTime: f64, time: f64) -> VocalTractTier {
    let mut thee = VocalTractTier_create(startTime, endTime);
    VocalTractTier_addVocalTract(&mut thee, time, me);
    thee
}
/// Como en Praat, si ya hay un punto en ese tiempo no se añade.
pub fn VocalTractTier_addVocalTract(me: &mut VocalTractTier, time: f64, vocaltract: &VocalTract) { me.d_vocalTracts.add_to_sorted_set(VocalTractPoint_create(vocaltract, time), |p| p.number) }
fn tracto(p: &VocalTractPoint) -> R<&VocalTract> { match &p.d_vocalTract { Some(v) => Ok(v), None => throw("VocalTractPoint vacío.") } }
fn seccion(me: &VocalTractTier, isection: usize) -> R<RealTier> {
    let mut t = RealTier_create(me.xmin, me.xmax);
    for p in &me.d_vocalTracts.at {
        let v = tracto(p)?;
        // Praat no lo comprueba y leería fuera de la matriz.
        require(isection <= v.nx as usize, || "Los VocalTract del VocalTractTier no tienen el mismo número de secciones.".into())?;
        RealTier_addPoint(&mut t, p.number, v.z[(1, isection)]);
    }
    Ok(t)
}
pub fn VocalTractTier_to_VocalTract(me: &VocalTractTier, time: f64) -> R<VocalTract> {
    (|| {
        require(!me.d_vocalTracts.at.is_empty(), || "The VocalTractTier should not be empty.".into())?;
        let v = tracto(&me.d_vocalTracts.at[0])?;
        let mut thee = VocalTract_create(v.nx, v.dx);
        for i in 1..=v.nx as usize { thee.z[(1, i)] = RealTier_getValueAtTime(&seccion(me, i)?, time) }
        Ok(thee)
    })().context(|| format!("{}: no VocalTract created.", messageName(me)))
}
pub fn VocalTractTier_to_LPC(me: &VocalTractTier, timeStep: f64) -> R<LPC> {
    (|| {
        require(!me.d_vocalTracts.at.is_empty(), || "The VocalTractTier should not be empty.".into())?;
        let numberOfFrames = ifloor((me.xmax - me.xmin) / timeStep)?;
        let n = tracto(&me.d_vocalTracts.at[0])?.nx;
        let mut thee = LPC_create(me.xmin, me.xmax, numberOfFrames, timeStep, timeStep / 2.0, n, 1.0 / (1000.0 * n as f64));
        let secciones = (1..=n as usize).map(|i| seccion(me, i)).collect::<R<Vec<_>>>()?;
        for i in 1..=numberOfFrames {
            let time = fma((i - 1) as f64, thee.dx, thee.x1);
            let area: VEC = secciones.iter().rev().map(|s| RealTier_getValueAtTime(s, time)).collect();
            let f = &mut thee.d_frames[i as usize - 1];
            LPC_Frame_init(f, n);
            f.a = VEClpc_from_area(&area);
            f.gain = 1e-6;
        }
        Ok(thee)
    })().context(|| ": not converted to LPC.".into())
}
