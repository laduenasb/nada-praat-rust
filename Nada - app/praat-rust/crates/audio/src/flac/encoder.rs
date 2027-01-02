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
//! external/flac/flac_stream_encoder.c, nivel 5 predeterminado, FLAC nativo.
use super::{bitwriter::BitWriter, crc, fixed, framing, lpc, md5::Md5, StreamInfo};

struct Rice {
    order: usize,
    parameters: Vec<usize>,
    bits: usize,
}

impl Rice {
    fn find_best_partition_order(residual: &[i64], predictor: usize, bps: usize) -> Self {
        let n = residual.len();
        let mut best = Self { order: 0, parameters: Vec::new(), bits: usize::MAX };
        for order in (0..=5.min(n.trailing_zeros() as usize)).rev() {
            let size = n >> order;
            if size <= predictor { continue; }
            let mut bits = 6;
            let mut parameters = Vec::new();
            for (i, part) in residual.chunks_exact(size).enumerate() {
                let part = if i == 0 { &part[predictor..] } else { part };
                let count = part.len();
                let sum = part.iter().map(|v| v.unsigned_abs() as usize).sum::<usize>();
                let mean = (sum.saturating_sub(1) * (0x40000/count)) >> 18;
                let k = (usize::BITS - mean.leading_zeros()) as usize;
                let k = k.min(if bps > 16 { 30 } else { 14 });
                parameters.push(k);
                // count_rice_bits_in_partition_ usa cuatro bits incluso para Rice2.
                bits += 4 + (1+k)*count + ((sum << 1) >> k) - count/2;
            }
            if bits < best.bits {
                best = Self { order, parameters, bits };
            }
        }
        best
    }

    fn write(&self, w: &mut BitWriter, residual: &[i64], predictor: usize) {
        let extended = self.parameters.iter().any(|&k| k >= 15);
        w.put(extended as i64, 2);
        w.put(self.order as i64, 4);
        let size = residual.len() >> self.order;
        for (i, &k) in self.parameters.iter().enumerate() {
            w.put(k as i64, 4 + extended as usize);
            for &v in &residual[(i*size).max(predictor)..(i+1)*size] {
                w.rice(v, k);
            }
        }
    }
}

enum Model {
    Constant,
    Verbatim,
    Predicted { order: usize, lp: Option<lpc::Predictor>, residual: Vec<i64>, rice: Rice },
}

struct Subframe {
    data: Vec<i64>,
    width: usize,
    wasted: usize,
    bits: usize,
    model: Model,
}

impl Subframe {
    fn evaluate(mut data: Vec<i64>, width: usize, bps: usize) -> Self {
        let mask = data.iter().fold(0, |a,&v| a | v);
        let wasted = if mask == 0 { 0 } else { mask.trailing_zeros() as usize };
        let width = width - wasted;
        for v in &mut data { *v >>= wasted; }
        let bits = 8 + wasted + data.len()*width;
        let mut s = Self { data, width, wasted, bits, model: Model::Verbatim };
        if s.data.len() <= 4 { return s; }
        if s.data.iter().all(|&v| v == s.data[0]) {
            s.model = Model::Constant;
            s.bits = 8 + wasted + width;
            return s;
        }
        if let Some((order, residual)) = fixed::best_predictor(&s.data, width) {
            s.evaluate_predictor(order, None, residual, bps);
        }
        if let Some(lp) = lpc::predictor(&s.data, width, bps) {
            let order = lp.coeff.len();
            let mut residual = s.data.clone();
            for i in order..s.data.len() {
                let sum = lp.coeff.iter().enumerate().map(|(j,&c)| c*s.data[i-j-1]).sum::<i64>();
                residual[i] -= sum >> lp.shift;
            }
            s.evaluate_predictor(order, Some(lp), residual, bps);
        }
        s
    }

    fn evaluate_predictor(&mut self, order: usize, lp: Option<lpc::Predictor>, residual: Vec<i64>, bps: usize) {
        if residual[order..].iter().any(|v| v.abs() > i32::MAX as i64) { return; }
        let rice = Rice::find_best_partition_order(&residual, order, bps);
        let overhead = lp.as_ref().map_or(0, |p| 9 + order*p.precision);
        let bits = 8 + self.wasted + order*self.width + overhead + rice.bits;
        if bits < self.bits {
            self.bits = bits;
            self.model = Model::Predicted { order, lp, residual, rice };
        }
    }

    fn write(&self, w: &mut BitWriter) {
        let kind = match &self.model {
            Model::Constant => 0,
            Model::Verbatim => 1,
            Model::Predicted { order, lp, .. } => if lp.is_some() { 31+order } else { 8+order },
        };
        w.put(kind as i64, 7);
        w.put((self.wasted > 0) as i64, 1);
        w.put(1, self.wasted);
        match &self.model {
            Model::Constant => w.put(self.data[0], self.width),
            Model::Verbatim => for &x in &self.data { w.put(x, self.width); },
            Model::Predicted { order, lp, residual, rice } => {
                for &x in &self.data[..*order] { w.put(x, self.width); }
                if let Some(p) = lp {
                    w.put(p.precision as i64 - 1, 4);
                    w.put(p.shift as i64, 5);
                    for &c in &p.coeff { w.put(c, p.precision); }
                }
                rice.write(w, residual, *order);
            }
        }
    }
}

const BLOCK: usize = 4096;
pub struct StreamEncoder {
    info: StreamInfo,
    buffer: Vec<Vec<i64>>,
    number: u32,
    output: Vec<u8>,
    md5: Md5,
    failed: bool,
}

impl StreamEncoder {
    pub fn new(channels: usize, rate: u32, bps: usize) -> Option<Self> {
        if !(1..=8).contains(&channels) || !matches!(bps, 8|12|16|20|24|32)
            || rate == 0 || !super::sample_rate_is_subset(rate)
            || !super::blocksize_is_subset(BLOCK as u32, rate) {
            return None;
        }
        let info = StreamInfo {
            min_block: BLOCK, max_block: BLOCK, min_frame: 0xffffff, max_frame: 0,
            rate, channels, bps, samples: 0, md5: [0;16],
        };
        Some(Self {
            info, buffer: vec![Vec::new();channels], number: 0,
            output: framing::metadata(info), md5: Md5::new(), failed: false,
        })
    }

    pub fn process_interleaved(&mut self, input: &[i32]) -> bool {
        if self.failed || input.len()%self.info.channels != 0 {
            self.failed = true;
            return false;
        }
        for sample in input.chunks_exact(self.info.channels) {
            if self.buffer[0].len() == BLOCK { self.process_frame(); }
            for (channel,&v) in self.buffer.iter_mut().zip(sample) {
                if !matches!(v >> (self.info.bps-1), -1|0) {
                    self.failed = true;
                    return false;
                }
                self.md5.update(&v.to_le_bytes()[..self.info.bps.div_ceil(8)]);
                channel.push(v as i64);
            }
        }
        true
    }

    fn process_frame(&mut self) {
        let n = self.buffer[0].len();
        let bps = self.info.bps;
        let mut signals = std::mem::replace(&mut self.buffer, vec![Vec::new();self.info.channels]);
        if self.info.channels == 2 {
            let mut mid = Vec::with_capacity(n);
            let mut side = Vec::with_capacity(n);
            for (&l,&r) in signals[0].iter().zip(&signals[1]) {
                mid.push((l+r)>>1);
                side.push(l-r);
            }
            signals.extend([mid,side]);
        }
        let sub: Vec<_> = signals.into_iter().enumerate().map(|(i,x)| {
            let side = self.info.channels == 2 && i == 3;
            Subframe::evaluate(x, bps + side as usize, bps)
        }).collect();
        let mut assignment = self.info.channels - 1;
        let mut indices: Vec<_> = (0..self.info.channels).collect();
        if self.info.channels == 2 {
            let choices = [(1,0,1), (8,0,3), (9,3,1), (10,2,3)];
            let &(a,i,j) = choices.iter().min_by_key(|&&(_,i,j)| sub[i].bits + sub[j].bits).unwrap();
            assignment = a;
            indices = vec![i,j];
        }
        let mut w = framing::frame_header(self.info, self.number, n, assignment);
        for i in indices { sub[i].write(&mut w); }
        let crc = crc::crc16(&w.bytes);
        w.bytes.extend_from_slice(&crc.to_be_bytes());
        self.info.min_frame = self.info.min_frame.min(w.bytes.len());
        self.info.max_frame = self.info.max_frame.max(w.bytes.len());
        self.info.samples += n as u64;
        self.output.extend_from_slice(&w.bytes);
        self.number += 1;
    }

    pub fn finish(mut self) -> Option<Vec<u8>> {
        if self.failed { return None; }
        if !self.buffer[0].is_empty() { self.process_frame(); }
        self.info.md5 = self.md5.finish();
        let header = framing::metadata(self.info);
        self.output[..header.len()].copy_from_slice(&header);
        Some(self.output)
    }
}
