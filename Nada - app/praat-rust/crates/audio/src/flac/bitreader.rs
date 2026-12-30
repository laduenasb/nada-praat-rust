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
//! external/flac/flac_bitreader.c y flac_deduplication_bitreader_read_rice_signed_block_c.h
use super:: { Error::*, Result };
pub(super) struct Bits<'a> { pub data: &'a [u8], pub pos: usize }

impl Bits<'_> {
    pub fn raw(&mut self, mut count: usize) -> Result<u64> {
        if count>self.data.len()*8-self.pos { return Err(Eof) }
        let mut v = 0;
        while count>0 {
            let byte = *self.data.get(self.pos/8).ok_or(Eof)?;
            let left = 8-self.pos%8;
            let n = count.min(left);
            v = (v<<n)|((byte>>(left-n)) as u64 & ((1<<n)-1));
            count -= n; self.pos += n;
        }
        Ok(v)
    }
    pub fn signed(&mut self, n: usize) -> Result<i64> {
        if n == 0 { return Ok(0) }
        Ok(((self.raw(n)? as i64)<<(64-n))>>(64-n))
    }
    pub fn unary(&mut self) -> Result<usize> {
        let start = self.pos;
        loop {
            let byte = *self.data.get(self.pos/8).ok_or(Eof)?<<(self.pos%8);
            if byte != 0 { self.pos += byte.leading_zeros() as usize+1;return Ok(self.pos-start-1) }
            self.pos += 8-self.pos%8;
        }
    }
    pub fn rice(&mut self, k: usize) -> Result<i64> {
        let q = self.unary()?;
        if q>(u32::MAX>>k) as usize { return Err(LostSync) }
        let u = ((q as i64)<<k)|self.raw(k)? as i64;
        Ok((u>>1)^-(u&1))
    }
    pub fn utf8(&mut self, wide: bool) -> Result<u64> {
        let h = self.raw(8)? as u8;
        let n = h.leading_ones();
        if n == 0 { return Ok(h as u64) }
        if n == 1 || n>6+wide as u32 { return Err(BadHeader) }
        let mut v = (h & (127>>n)) as u64;
        for _ in 1..n { let b = self.raw(8)?;if b>>6 != 2 { return Err(BadHeader) } v = v<<6|(b&63) }
        Ok(v)
    }
}

