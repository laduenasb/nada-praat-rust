// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Spectrum_and_Spectrogram.cpp (David Weenink & Paul Boersma), sin los dibujos.
use super::*;
pub fn Spectrogram_to_Spectrum(me: &Spectrogram, tim: f64) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let mut thee = Spectrum_create(me.ymax, me.ny)?;
        thee.xmin = me.ymin;
        thee.xmax = me.ymax;
        thee.x1 = me.y1;
        thee.dx = me.dy;
        let itime = Melder_clipped(1, Sampled_xToNearestIndex(me, tim)?, me.nx);
        for ifreq in 1..=me.ny {
            let value = me.z[p(ifreq, itime)];
            if value < 0.0 {
                return throw("Negative values in spectrogram.");
            }
            thee.z[p(1, ifreq)] = sqrt(value);
            thee.z[p(2, ifreq)] = 0.0;
        }
        Ok(thee)
    })().context(|| format!("{}: spectral slice not extracted.", messageName(me)))
}
pub fn Spectrum_to_Spectrogram(me: &Spectrum) -> R<Spectrogram> {
    (|| -> R<Spectrogram> {
        let mut thee = Spectrogram_create(0.0, 1.0, 1, 1.0, 0.5, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        for i in 1..=me.nx {
            thee.z[p(i, 1)] = fma(me.z[p(1, i)], me.z[p(1, i)], me.z[p(2, i)] * me.z[p(2, i)]);
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Spectrogram.", messageName(me)))
}

