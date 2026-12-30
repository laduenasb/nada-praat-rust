/* libFLAC - Free Lossless Audio Codec library
 * Copyright (C) 2000-2009  Josh Coalson
 * Copyright (C) 2011-2025  Xiph.Org Foundation
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 *
 * - Redistributions of source code must retain the above copyright
 * notice, this list of conditions and the following disclaimer.
 *
 * - Redistributions in binary form must reproduce the above copyright
 * notice, this list of conditions and the following disclaimer in the
 * documentation and/or other materials provided with the distribution.
 *
 * - Neither the name of the Xiph.org Foundation nor the names of its
 * contributors may be used to endorse or promote products derived from
 * this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
 * ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
 * LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
 * A PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE FOUNDATION OR
 * CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
 * EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
 * PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
 * PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
 * LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
 * NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
 * SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */
//! external/flac/flac_lpc.c, FLAC__lpc_restore_signal_wide
pub(super) fn restore_signal(data: &mut [i64], coeff: &[i64], shift: u64) {
    for i in coeff.len()..data.len() {
        let mut sum = 0i64;
        for (j, &c) in coeff.iter().enumerate() { sum = sum.wrapping_add(c.wrapping_mul(data[i-j-1])); }
        data[i] = data[i].wrapping_add(sum>>shift);
    }
}

pub(super) struct Predictor {
    pub coeff: Vec<i64>,
    pub shift: usize,
    pub precision: usize,
}

fn expected_bits(error: f64, n: usize) -> f64 {
    if error < 0.0 { return 1e32; }
    (0.5 * (0.5 / n as f64 * error).ln() / std::f64::consts::LN_2).max(0.0)
}

/// FLAC__lpc_compute_lp_coefficients y FLAC__lpc_compute_best_order, nivel 5.
pub(super) fn predictor(x: &[i64], width: usize, bps: usize) -> Option<Predictor> {
    let precision = match bps {
        0..=15 => 5.max(2 + bps/2),
        16 => 12,
        _ => 15,
    };
    let max_order = 8.min(x.len()-1);
    let data = super::window::tukey(x);
    let mut autoc = [0.0; 9];
    for lag in 0..=max_order {
        for i in lag..data.len() {
            autoc[lag] = data[i].mul_add(data[i-lag], autoc[lag]);
        }
    }
    let mut error = autoc[0];
    if error == 0.0 { return None; }
    let mut lpc = [0.0f64; 8];
    let mut best_bits = u32::MAX as f64;
    let mut best = None;
    for i in 0..max_order {
        let mut r = -autoc[i+1];
        for j in 0..i {
            r = (-lpc[j]).mul_add(autoc[i-j], r);
        }
        r /= error;
        lpc[i] = r;
        for j in 0..i/2 {
            let t = lpc[j];
            lpc[j] = r.mul_add(lpc[i-1-j], t);
            lpc[i-1-j] = r.mul_add(t, lpc[i-1-j]);
        }
        if i%2 == 1 {
            lpc[i/2] = lpc[i/2].mul_add(r, lpc[i/2]);
        }
        error *= (-r).mul_add(r, 1.0);
        let order = i+1;
        let bits = expected_bits(error, x.len()).mul_add(
            (x.len()-order) as f64, (order*(width+precision)) as f64);
        if bits < best_bits {
            best_bits = bits;
            let lp = lpc[..order].iter().map(|v| (-v) as f32).collect::<Vec<_>>();
            best = Some((lp, error));
        }
        if error == 0.0 { break; }
    }
    let (lp, err) = best?;
    if expected_bits(err, x.len()-lp.len()) >= width as f64 { return None; }
    let precision = if width <= 17 {
        precision.min(32 - width - lp.len().ilog2() as usize)
    } else { precision };
    quantize_coefficients(&lp, precision)
}

fn quantize_coefficients(lp: &[f32], precision: usize) -> Option<Predictor> {
    let max = lp.iter().map(|x| x.abs() as f64).fold(0.0, f64::max);
    if max == 0.0 || !max.is_finite() { return None; }
    let exponent = (max.to_bits() >> 52) as i32 - 1023;
    let shift = (precision as i32 - exponent - 2).min(15);
    if shift < -16 { return None; }
    let limit = 1i64 << (precision-1);
    let mut error = 0.0;
    let mut coeff = Vec::new();
    for &v in lp {
        error = (v as f64).mul_add(2f64.powi(shift), error);
        let q = (error.round() as i64).clamp(-limit, limit-1);
        coeff.push(q);
        error -= q as f64;
    }
    Some(Predictor { coeff, shift: shift.max(0) as usize, precision })
}
