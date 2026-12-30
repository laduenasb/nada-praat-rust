// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_to_Harmonicity_GNE.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: índice en f64
pub fn bandFilter(me: &mut Spectrum, fmid: f64, bandwidth: f64) {
    let (nx, dx, x1) = (me.nx, me.dx, me.x1); let (re, im) = dos_filas(&mut me.z, 1, 2);
    let fmin = fmid - bandwidth / 2.0;
    let fmax = fmid + bandwidth / 2.0;
    let twopibybandwidth = 2.0 * NUMpi / bandwidth;
    for col in 1..=nx {
        let x = fma((col - 1) as f64, dx, x1);
        if x < fmin || x > fmax {
            re[u(col)] = 0.0;
            im[u(col)] = 0.0;
        } else {
            let factor = fma(0.5, cos(twopibybandwidth * (x - fmid)), 0.5);
            re[u(col)] *= factor;
            im[u(col)] *= factor;
        }
    }
}
use praat_melder::progreso::Monitor;
pub fn Sound_to_Harmonicity_GNE(me: &Sound, fmin: f64, fmax: f64, bandwidth: f64, step: f64) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut envelope: Vec<Sound> = vec![Default::default(); (1 + 100) as usize];
        let mut nenvelopes = Melder_ifloor((fmax - fmin) / step)?;
        let mut original10k = Sound_resample(me, 10000.0, 500)?;
        Vector_subtractMean(&mut original10k);
        let duration = me.xmax - me.xmin;
        let lpc = alg::Sound_to_LPC_auto(&original10k, 13, 30e-3, 10e-3, 1e9)?;
        let flat = alg::LPC_Sound_filterInverse(&lpc, &original10k)?;
        let flatSpectrum = Sound_to_Spectrum(&flat, true)?;
        let mut hilbertSpectrum = copia(&flatSpectrum);
        for col in 1..=hilbertSpectrum.nx {
            hilbertSpectrum.z[p(1, col)] = flatSpectrum.z[p(2, col)];
            hilbertSpectrum.z[p(2, col)] = -flatSpectrum.z[p(1, col)];
        }
        let mut fmid = fmin;
        let mut ienvelope = 1;
        let _monitor = Monitor::nuevo("Computing Hilbert envelopes...")?;
        while fmid <= fmax {
            // Con más de 100 bandas, Praat escribe fuera de la tabla y se cae.
            if ienvelope > 100 { return throw("Too many frequency bands (more than 100).") }
            let mut bandSpectrum = copia(&flatSpectrum);
            let mut hilbertBandSpectrum = copia(&hilbertSpectrum);
            bandFilter(&mut bandSpectrum, fmid, bandwidth);
            bandFilter(&mut hilbertBandSpectrum, fmid, bandwidth);
            let band = Spectrum_to_Sound(&bandSpectrum)?;
            Monitor::avisa(ienvelope as f64 / (nenvelopes as f64 + 1.0),
                &format!("Computing Hilbert envelope {ienvelope}..."))?;
            let hilbertBand = Spectrum_to_Sound(&hilbertBandSpectrum)?;
            envelope[u(ienvelope)] = Sound_extractPart(&band, 0.0, duration, kSound_windowShape::RECTANGULAR, 1.0, true)?;
            for col in 1..=envelope[u(ienvelope)].nx {
                let self_ = envelope[u(ienvelope)].z[p(1, col)];
                let other = hilbertBand.z[p(1, col)];
                envelope[u(ienvelope)].z[p(1, col)] = hypot(self_, other);
            }
            Vector_subtractMean(&mut envelope[u(ienvelope)]);
            fmid += step;
            ienvelope += 1;
        }
        nenvelopes = ienvelope - 1;
        let mut m = Matrix_createSimple(nenvelopes, nenvelopes)?;
        for row in 2..=nenvelopes {
            for col in 1..=row - 1 {
                let crossCorrelation = Sounds_crossCorrelate_short(&envelope[u(row)], &envelope[u(col)], -3.1e-4, 3.1e-4, true)?;
                let ccmax = Vector_getMaximum(&crossCorrelation, 0.0, 0.0, kVector_peakInterpolation::NONE);
                m.z[p(row, col)] = ccmax;
            }
        }
        for row in 2..=nenvelopes {
            for col in 1..=row - 1 {
                if ((row - col).abs() as f64) < bandwidth / 2.0 / step {
                    m.z[p(row, col)] = 0.0;
                }
            }
        }
        Ok(m)
    })().context(|| format!("{}: not converted to Harmonicity (GNE).", messageName(me)))
}

