// SPDX-License-Identifier: GPL-3.0-or-later
//! De sys/Collection.h, fon/AnyTier.h y fon/RealTier.h (Paul Boersma): colecciones ordenadas y las clases con puntos.
use super::*;

/// SortedSetOfDoubleOf: el número por el que se ordena (en Praat, TextInterval usa su xmin por estar en el mismo sitio de la memoria).
pub trait Numero { fn numero(&self) -> f64; }
macro_rules! numeros { ($($c:ident)*) => { $(impl Numero for $c { fn numero(&self) -> f64 { self.number } })* } }
numeros!(RealPoint TextPoint FormantPoint AnyPoint SimpleDouble);
impl Numero for TextInterval { fn numero(&self) -> f64 { self.xmin } }
/// addItem_move en una SortedSetOfDoubleOf: el sitio según el número; si ya hay uno igual, se desecha (None).
pub fn agrega<T: Numero>(me: &mut CollectionOf<T>, x: T) -> Option<&mut T> {
    let n = me.at.len(); let v = x.numero();
    let i = if n == 0 || v > me.at[n - 1].numero() { n } else if v == me.at[n - 1].numero() { return None } else if v < me.at[0].numero() { 0 } else if v == me.at[0].numero() { return None } else {
        let (mut left, mut right) = (0, n - 1);   // left < x < right
        while left + 1 < right { let mid = (left + right) / 2; if v >= me.at[mid].numero() { left = mid } else { right = mid } }
        if v == me.at[left].numero() { return None } left + 1
    };
    me.at.insert(i, x); Some(&mut me.at[i])
}

/// AnyTier: cualquier clase con puntos en el tiempo.
pub trait PorTiempo: Data {
    fn f(&self) -> &Function;
    fn n(&self) -> i64;
    fn num(&self, i: i64) -> f64;
    fn quita(&mut self, i: i64);
}
macro_rules! por_tiempo { ($($c:ident)*) => { $(impl PorTiempo for $c {
    fn f(&self) -> &Function { self }
    fn n(&self) -> i64 { self.points.at.len() as i64 }
    fn num(&self, i: i64) -> f64 { self.points.at[u(i)].number }
    fn quita(&mut self, i: i64) { self.points.at.remove(u(i)); }
})* } }
por_tiempo!(RealTier PitchTier IntensityTier DurationTier AmplitudeTier SpectrumTier TextTier FormantTier);
impl PorTiempo for ERPTier {
    fn f(&self) -> &Function { self }
    fn n(&self) -> i64 { self.points.at.len() as i64 }
    fn num(&self, i: i64) -> f64 { self.points.at[u(i)].number }
    fn quita(&mut self, i: i64) { self.points.at.remove(u(i)); }
}
impl PorTiempo for VocalTractTier {
    fn f(&self) -> &Function { self }
    fn n(&self) -> i64 { self.d_vocalTracts.at.len() as i64 }
    fn num(&self, i: i64) -> f64 { self.d_vocalTracts.at[u(i)].number }
    fn quita(&mut self, i: i64) { self.d_vocalTracts.at.remove(u(i)); }
}

/// RealTier y las clases que salen de ella: lo que en Praat se elige con `klas`.
pub trait TierReal: Data + Default { fn real_mut(&mut self) -> &mut RealTier; fn real(&self) -> &RealTier; fn nombre() -> &'static str { Self::default().class_info().name } }
macro_rules! tier_real { ($($c:ident)*) => { $(impl TierReal for $c { fn real_mut(&mut self) -> &mut RealTier { self } fn real(&self) -> &RealTier { self } })* } }
tier_real!(RealTier PitchTier IntensityTier DurationTier AmplitudeTier SpectrumTier);

#[derive(Default, Clone, Copy)]
pub struct MelderCountAndFraction { pub count: i64, pub numerator: f64, pub denominator: f64 }
impl MelderCountAndFraction { pub fn get(&self) -> f64 { if self.denominator == 0.0 { undefined } else { self.numerator / self.denominator } } }
pub fn Function_init(me: &mut Function, xmin: f64, xmax: f64) { me.xmin = xmin; me.xmax = xmax; }
/// v_shiftX y v_scaleX de cualquier Function: `f` mueve cada tiempo (como si fuera un punto) y `dx` cada paso de muestreo.
fn mueve(me: &mut dyn Data, f: &dyn Fn(&mut f64), dx: f64) {
    let a = me.as_any_mut();
    macro_rules! hijos { ($x:expr, $($c:ident)*) => { $(if let Some(y) = $x.$c.as_mut() { mueve(&mut **y, f, dx) })* } }
    macro_rules! puntos { ($($c:ident)*) => { $(if let Some(x) = a.downcast_mut::<$c>() { f(&mut x.xmin); f(&mut x.xmax); for y in x.points.at.iter_mut() { f(&mut y.number) } return })* } }
    puntos!(RealTier PitchTier IntensityTier DurationTier AmplitudeTier SpectrumTier TextTier FormantTier);
    if let Some(x) = a.downcast_mut::<PointProcess>() { f(&mut x.xmin); f(&mut x.xmax); for y in x.t.iter_mut() { f(y) } return }
    if let Some(x) = a.downcast_mut::<IntervalTier>() { f(&mut x.xmin); f(&mut x.xmax); for y in x.intervals.at.iter_mut() { f(&mut y.xmin); f(&mut y.xmax) } return }
    if let Some(x) = a.downcast_mut::<TextGrid>() { f(&mut x.xmin); f(&mut x.xmax); for y in x.tiers.iter_mut().flat_map(|t| t.items.iter_mut()) { mueve(&mut **y, f, dx) } return }
    if let Some(x) = a.downcast_mut::<FormantGrid>() { f(&mut x.xmin); f(&mut x.xmax); for y in x.formants.at.iter_mut().chain(x.bandwidths.at.iter_mut()) { mueve(y, f, dx) } return }
    if let Some(x) = a.downcast_mut::<Manipulation>() { f(&mut x.xmin); f(&mut x.xmax); hijos!(x, sound pulses pitch duration lpc); return }
    if let Some(x) = <Sampled as crate::clases::Clase>::de_mut(me) { f(&mut x.xmin); f(&mut x.xmax); f(&mut x.x1); x.dx *= dx; return }
    let x = funcion_mut(me); f(&mut x.xmin); f(&mut x.xmax);
}
pub fn Function_shiftXBy(me: &mut dyn Data, shift: f64) { mueve(me, &|x| NUMshift(x, 0.0, shift), 1.0) }
pub fn Function_shiftXTo(me: &mut dyn Data, xfrom: f64, xto: f64) { mueve(me, &|x| NUMshift(x, xfrom, xto), 1.0) }
pub fn Function_scaleXBy(me: &mut dyn Data, factor: f64) { mueve(me, &|x| NUMscale(x, 0.0, 1.0, 0.0, factor), factor) }
pub fn Function_scaleXTo(me: &mut dyn Data, xminto: f64, xmaxto: f64) { let g = funcion(me); let (a, b) = (g.xmin, g.xmax); mueve(me, &|x| NUMscale(x, a, b, xminto, xmaxto), (xmaxto - xminto) / (b - a)) }
pub fn Melder_roundTowardsZero(x: f64) -> f64 { x.trunc() }
