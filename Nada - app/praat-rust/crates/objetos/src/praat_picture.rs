// SPDX-License-Identifier: GPL-3.0-or-later
//! PraatPictureFunction, de sys/praat_picture.cpp (Paul Boersma): el objeto que ve la fórmula de «Draw function...». No se guarda ni está en la lista de clases.
#![allow(non_upper_case_globals)]
use crate::thing::{data_class, ClassInfo, Daata, Daata_class};

#[derive(Debug, Default)]
pub struct PraatPictureFunction { pub base: Daata, pub xmin: f64, pub xmax: f64, pub dx: f64, pub x1: f64, pub nx: i64 }
impl std::ops::Deref for PraatPictureFunction { type Target = Daata; fn deref(&self) -> &Daata { &self.base } }
impl std::ops::DerefMut for PraatPictureFunction { fn deref_mut(&mut self) -> &mut Daata { &mut self.base } }
pub static PraatPictureFunction_class: ClassInfo = ClassInfo { name: "PraatPictureFunction", parent: Some(&Daata_class), version: 0, create: || Box::new(PraatPictureFunction::default()), collection: None };
data_class!(PraatPictureFunction, PraatPictureFunction_class);
impl PraatPictureFunction {
    fn v1_copy(&self, thee: &mut Self) { (thee.xmin, thee.xmax, thee.dx, thee.x1, thee.nx) = (self.xmin, self.xmax, self.dx, self.x1, self.nx) }
}
