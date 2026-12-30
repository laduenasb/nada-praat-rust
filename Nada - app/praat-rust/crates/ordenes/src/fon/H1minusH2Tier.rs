// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/H1minusH2Tier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn H1minusH2Tier_create(tmin: f64, tmax: f64) -> R<H1minusH2Tier> {
    (|| -> R<H1minusH2Tier> {
        let mut me = H1minusH2Tier::default();
        RealTier_init(&mut me, tmin, tmax);
        Ok(me)
    })().context(|| "H1minusH2Tier not created.".into())
}
pub fn RealTier_to_H1minusH2Tier(me: &RealTier) -> R<H1minusH2Tier> {
    (|| -> R<H1minusH2Tier> {
        let mut thee = H1minusH2Tier::default();
        RealTier::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to H1minusH2Tier.", messageName(me)))
}
pub fn Sound_getHarmonicStrength(me: &Sound, tmin: f64, tmax: f64, harmonic: i64) -> f64 {
    let mut imin = 0;
    let mut imax = 0;
    let n = Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax);
    if n < 3 {
        return undefined;
    }
    let mut cosine = vec![0.0; (n) as usize];
    let mut sine = vec![0.0; (n) as usize];
    for i in 1..=n {
        let phase = harmonic as f64 * NUM2pi * (i as f64 - 0.5) / n as f64;
        cosine[u(i)] = cos(phase);
        sine[u(i)] = sin(phase);
    }
    let mut re = Largo::from(0.0);
    let mut im = Largo::from(0.0);
    for ichan in 1..=me.ny {
        re += Largo::from(NUMinner(part(&me.z.row(ichan as usize), imin, imax), &cosine));
        im += Largo::from(NUMinner(part(&me.z.row(ichan as usize), imin, imax), &sine));
    }
    sqr(re.f64()) + sqr(im.f64())
}
pub fn PointProcess_Sound_to_H1minusH2Tier_u(me: &PointProcess, you: &Sound, mut tmin: f64, mut tmax: f64, pmin: f64, pmax: f64, maximumPeriodFactor: f64) -> R<H1minusH2Tier> {
    (|| -> R<H1minusH2Tier> {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let peaks = &PointProcess_getWindowPoints(me, tmin, tmax);
        let mut him = H1minusH2Tier_create(tmin, tmax)?;
        for i in peaks.first + 1..=peaks.last {
            let period = me.t[u(i)] - me.t[u(i - 1)];
            if pmin == pmax || (period >= pmin && period <= pmax) {
                let h1_Pa2 = Sound_getHarmonicStrength(you, me.t[u(i - 1)], me.t[u(i)], 1);
                let h2_Pa2 = Sound_getHarmonicStrength(you, me.t[u(i - 1)], me.t[u(i)], 2);
                let h1minusH2 = 10.0 * log10(h1_Pa2 / h2_Pa2);
                if isdefined(h1minusH2) {
                    RealTier_addPoint(&mut him, 0.5 * (me.t[u(i - 1)] + me.t[u(i)]), h1minusH2)?;
                }
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: not converted to H1minusH2Tier.", messageName(me), messageName(you)))
}

