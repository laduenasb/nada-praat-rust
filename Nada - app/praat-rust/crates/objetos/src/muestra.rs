// SPDX-License-Identifier: GPL-3.0-or-later
//! Valores de los objetos de muestra (solo para pruebas) y las relaciones entre campos que Praat exige al leer.
use crate::clases::*;
use crate::thing::*;
pub struct Azar(pub u64);
impl Azar {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    pub fn small(&mut self) -> i64 { 1 + (self.next() >> 33) as i64 % 3 }
    pub fn between(&mut self, a: i32, b: i32) -> i32 { a + ((self.next() >> 33) as i32 & i32::MAX) % (b - a + 1) }
    pub fn flip(&mut self) -> bool { self.next() >> 40 & 1 == 1 }
    pub fn real(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 * 3.0 + 0.1 }
    pub fn real32(&mut self) -> f64 { (self.next() >> 50) as f64 / 1024.0 }   // exacto en 32 bits
    pub fn string(&mut self) -> Option<String> { Some(["a", "", "la \"nota\"", "ñandú", "राग", "𝄞x", "b c"][self.between(0, 6) as usize].into()) }
}
impl Daata { pub fn fill(&mut self, _g: &mut Azar) {} }
pub fn fix(me: &mut dyn Data) {
    let any = me.as_any_mut();
    if let Some(x) = any.downcast_mut::<FFNet>() {
        let mut previous = x.numberOfInputs;
        x.numberOfWeights = 0;
        for n in &x.numberOfUnitsInLayer { x.numberOfWeights += n * (previous + 1); previous = *n; }
        x.numberOfOutputs = previous;
        x.w = (0..x.numberOfWeights).map(|i| i as f64 / 3.0).collect();
    } else if let Some(x) = any.downcast_mut::<DTW>() {
        x.path = (1..=x.pathLength).map(|i| DTW_Path { x: i.min(x.nx), y: i.min(x.ny) }).collect();
    } else if let Some(x) = any.downcast_mut::<Permutation>() {
        x.p = (1..=x.numberOfElements).rev().collect();
    } else if let Some(x) = any.downcast_mut::<OTGrammar>() {
        for t in &mut x.tableaus { for c in &mut t.candidates { c.numberOfConstraints = x.numberOfConstraints; c.marks = (0..x.numberOfConstraints).collect(); } }
        x.index = (1..=x.numberOfConstraints).collect();
    } else if let Some(x) = any.downcast_mut::<OTMulti>() {
        x.index = (1..=x.numberOfConstraints).collect();
        for c in &mut x.candidates { c.numberOfConstraints = x.numberOfConstraints; c.marks = (0..x.numberOfConstraints).collect(); }
    } else if let Some(x) = any.downcast_mut::<SpeechSynthesizer>() {
        // Nombres válidos: la comprobación contra las tablas de espeak está pendiente (PENDIENTE.md).
        x.d_languageName = Some("English (Great Britain)".into());
        x.d_phonemeSetName = x.d_languageName.clone();
        x.d_voiceName = Some("Female1".into());
    } else if let Some(x) = any.downcast_mut::<WordList>() {
        x.string = Some("casa\ncasco\nñu\n".into());
        x.length = 14;
    } else if let Some(x) = any.downcast_mut::<ParamCurve>() {
        for s in [&mut x.x, &mut x.y] { let mut s_ = Sound::default(); s_.fill(&mut Azar(7)); *s = Some(Box::new(s_)); }
    } else if let Some(x) = any.downcast_mut::<IntervalTier>() {
        for (i, t) in x.intervals.at.iter_mut().enumerate() { (t.xmin, t.xmax) = (2.0 * i as f64, 2.0 * i as f64 + 2.0); }
    } else if let Some(x) = any.downcast_mut::<StringSet>() {
        x.items.sort_by_key(|i| i.as_any().downcast_ref::<SimpleString>().unwrap().string.clone());
        x.items.dedup_by_key(|i| i.as_any().downcast_ref::<SimpleString>().unwrap().string.clone());
    } else if let Some(x) = any.downcast_mut::<FunctionList>() {
        x.items.clear();
        let mut a = IntervalTier::default();
        a.fill(&mut Azar(3));
        let mut b = TextTier::default();
        b.fill(&mut Azar(5));
        x.items.push(Box::new(a));
        x.items.push(Box::new(b));
    }
}
