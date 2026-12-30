/*
 * libmad - MPEG audio decoder library
 * Copyright (C) 2000-2004 Underbit Technologies, Inc.
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 2 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program; if not, write to the Free Software
 * Foundation, Inc., 59 Temple Place, Suite 330, Boston, MA  02111-1307  USA
 *
 * $Id: bit.c,v 1.12 2004/01/23 09:41:32 rob Exp $
 */
//! external/mp3/mad_bit.c
#[derive(Clone,Copy)]
pub(super) struct Bits<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl Bits<'_> {
    pub fn read(&mut self, mut n: usize) -> Option<usize> {
        let mut x = 0;
        while n > 0 {
            let left = 8-self.pos%8;
            let count = n.min(left);
            let byte = *self.data.get(self.pos/8)? as usize;
            x = (x << count) | ((byte >> (left-count)) & ((1<<count)-1));
            self.pos += count;
            n -= count;
        }
        Some(x)
    }

    pub fn crc(mut self, n: usize, mut crc: u16) -> Option<u16> {
        for _ in 0..n {
            let msb = self.read(1)? as u16 ^ (crc >> 15);
            crc <<= 1;
            if msb != 0 { crc ^= 0x8005; }
        }
        Some(crc)
    }
}
