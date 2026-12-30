// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/LongSound.h (Paul Boersma, David Weenink): el objeto de un archivo de sonido que no se carga entero. No tiene _def.h ni se puede guardar, así que no sale del generador.
//! Las funciones que leen el archivo están en praat-ordenes (fon/LongSound.rs).
#![allow(non_snake_case, non_upper_case_globals)]
use crate::{clases::{SampledXY, SampledXY_class}, thing::ClassInfo};
use praat_melder::{abcio::{BinIn, BinOut}, readtext::MelderReadText, throw, writefile::TextOut, R};
use std::{any::Any, rc::Rc};

pub struct LongSound {
    pub base: SampledXY,
    pub file: String,
    /// f, flacDecoder y mp3f: el archivo abierto, que pone praat-ordenes.
    pub f: Option<Rc<dyn Any>>,
    pub audioFileType: i32,
    pub encoding: i32,
    pub numberOfBytesPerSamplePoint: i64,
    pub numberOfChannels: i64,
    pub sampleRate: f64,
    pub startOfData: i64,
    pub bufferLength: f64,
    pub nmax: i64,
    /// Siempre de 16 bits, porque Praat siempre reproduce en 16 bits.
    pub buffer: Vec<i16>,
    pub imin: i64,
    pub imax: i64,
}
impl Default for LongSound {
    fn default() -> Self {
        Self { base: Default::default(), file: String::new(), f: None, audioFileType: 0, encoding: 0, numberOfBytesPerSamplePoint: 0, numberOfChannels: 0, sampleRate: 0.0, startOfData: 0, bufferLength: 0.0, nmax: 0,
            buffer: vec![], imin: 1, imax: 0 }
    }
}
impl std::fmt::Debug for LongSound { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "LongSound {:?} {:?}", self.file, self.base) } }
impl std::ops::Deref for LongSound { type Target = SampledXY; fn deref(&self) -> &SampledXY { &self.base } }
impl std::ops::DerefMut for LongSound { fn deref_mut(&mut self) -> &mut SampledXY { &mut self.base } }
pub static LongSound_class: ClassInfo = ClassInfo { name: "LongSound", parent: Some(&SampledXY_class), version: 0, create: || Box::new(LongSound::default()), collection: None };
crate::thing::data_class!(LongSound, LongSound_class);
fn no() -> R<()> { throw("Objects of class LongSound cannot be written.") }
impl LongSound {
    pub fn invalidateBuffer(&mut self) { self.imin = 1; self.imax = 0; }
    /// Praat vuelve a abrir el archivo (LongSound_init); aquí la copia comparte el archivo abierto y estrena memoria.
    pub fn v1_copy(&self, thee: &mut LongSound) {
        self.base.v1_copy(&mut thee.base);
        *thee = LongSound { base: std::mem::take(&mut thee.base), file: self.file.clone(), f: self.f.clone(), buffer: vec![0; self.buffer.len()], imin: 1, imax: 0, ..*self };
    }
    pub fn v1_equal(&self, thee: &LongSound) -> bool { self.base.v1_equal(&thee.base) }
    pub fn v1_can_write_as_encoding(&self, _: u32) -> bool { true }
    pub fn v1_write_text(&self, _: &mut TextOut) -> R<()> { no() }
    pub fn v1_read_text(&mut self, _: &mut MelderReadText, _: i32, _: &ClassInfo) -> R<()> { no() }
    pub fn v1_write_binary(&self, _: &mut BinOut) -> R<()> { no() }
    pub fn v1_read_binary(&mut self, _: &mut BinIn, _: i32, _: &ClassInfo) -> R<()> { no() }
}
