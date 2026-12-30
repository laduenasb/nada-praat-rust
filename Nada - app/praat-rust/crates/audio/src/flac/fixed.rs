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
//! external/flac/flac_fixed.c, FLAC__fixed_restore_signal_wide
pub(super) fn restore_signal(data: &mut [i64], order: usize) {
    for i in order..data.len() {
        data[i] += match order {
            0 => 0,
            1 => data[i-1],
            2 => (data[i-1]<<1)-data[i-2],
            3 => 3*(data[i-1]-data[i-2])+data[i-3],
            4 => 4*(data[i-1]+data[i-3])-6*data[i-2]-data[i-4],
            _ => unreachable!()
        }
    }
}

/// FLAC__fixed_compute_best_predictor y variante limit_residual.
pub(super) fn best_predictor(x: &[i64], width: usize) -> Option<(usize, Vec<i64>)> {
    let mut residual = x.to_vec();
    let mut best = None;
    let mut smallest = u64::MAX;
    for order in 0..=4 {
        if order > 0 {
            for i in (order..x.len()).rev() {
                residual[i] -= residual[i-1];
            }
        }
        let start = if width < 28 { 4 } else { order };
        if residual[start..].iter().any(|v| v.abs() > i32::MAX as i64) {
            continue;
        }
        let total = residual[start..].iter().map(|v| v.unsigned_abs()).sum::<u64>();
        if total < smallest {
            smallest = total;
            best = Some((order, residual.clone()));
        }
    }
    let ln2 = std::f64::consts::LN_2;
    let estimate = (ln2 * smallest as f64 / (x.len()-4) as f64).ln() / ln2;
    if estimate as f32 >= width as f32 { None } else { best }
}
