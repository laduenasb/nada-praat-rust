// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Tube.cpp (David Weenink 1993-2020).
use crate::comun::*;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{Area, Tube, Tube_Frame, RC};

pub fn Tube_Frame_init(me: &mut Tube_Frame, numberOfSegments: integer, length: f64) -> R<()> {
    me.numberOfSegments = numberOfSegments as i16;
    me.length = length;
    require(numberOfSegments > 0, || "Number of segments should be a natural number.".into())?;
    me.c = vec![0.0; numberOfSegments as usize];
    Ok(())
}
pub fn Tube_Frames_rc_into_area(me: &Tube_Frame, thee: &mut Tube_Frame) -> R<()> {
    require(me.numberOfSegments <= thee.numberOfSegments, || "Number of segments to big.".into())?;
    thee.c = VECarea_from_rc(&me.c);
    Ok(())
}
pub fn Tube_init(me: &mut Tube, tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, maxNumberOfSegments: integer, defaultLength: f64) {
    me.maxNumberOfSegments = maxNumberOfSegments as i16;
    Sampled_init(me, tmin, tmax, nt, dt, t1);
    me.frame = (0..nt).map(|_| { let mut f = Tube_Frame::default(); f.length = defaultLength; f }).collect();
}
pub fn Area_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, maxNumberOfSegments: integer, defaultLength: f64) -> Area {
    let mut me = Area::default();
    Tube_init(&mut me, tmin, tmax, nt, dt, t1, maxNumberOfSegments, defaultLength);
    me
}
pub fn RC_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64, maxnCoefficients: integer, defaultLength: f64) -> RC {
    let mut me = RC::default();
    Tube_init(&mut me, tmin, tmax, nt, dt, t1, maxnCoefficients, defaultLength);
    me
}
