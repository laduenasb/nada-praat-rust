// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Delta.cpp. Copyright (C) 1992-2005,2011,2012,2014-2017,2019 Paul Boersma
macro_rules! tubo { ($($c:ident)*) => { #[derive(Clone, Default)] pub struct Delta_Tube { pub left1: usize, pub left2: usize, pub right1: usize, pub right2: usize, $(pub $c: f64),* } } }
tubo!(parallel Dxeq Dyeq Dzeq mass k1 k3 Brel s1 s3 dy k1left1 k1left2 k1right1 k1right2 Jhalf Jleft Jleftnew Jright Jrightnew Qhalf Qleft Qleftnew Qright Qrightnew Dx Dxnew dDxdt dDxdtnew Dxhalf Dy Dynew dDydt dDydtnew Dz
    A Ahalf Anew V Vnew e ehalf eleft eleftnew eright erightnew p phalf pleft pleftnew pright prightnew Kleft Kleftnew Kright Krightnew Pturbright Pturbrightnew B r R DeltaP v);
pub fn Delta_create(n: usize) -> Vec<Delta_Tube> { vec![Delta_Tube { parallel: 1.0, ..Default::default() }; n + 1] }
