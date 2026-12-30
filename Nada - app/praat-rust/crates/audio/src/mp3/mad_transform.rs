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
 * $Id: layer3.c,v 1.43 2004/01/23 09:41:32 rob Exp $
 */
//! external/mp3/mad_layer3.c
use super::{mul, mad_bands::*, mad_imdct::IMDCT};

fn fastsdct(x: &[i32;9], y: &mut [i32]) {
    let c0 = 0x1f838b8d;
    let c1 = 0x1bb67ae8;
    let c2 = 0x18836fa3;
    let c3 = 0x1491b752;
    let c4 = 0x0af1d43a;
    let c5 = 0x058e86a0;
    let c6 = -0x1e11f642;
    let a0 = x[3] + x[5];
    let a1 = x[3] - x[5];
    let a2 = x[6] + x[2];
    let a3 = x[6] - x[2];
    let a4 = x[1] + x[7];
    let a5 = x[1] - x[7];
    let a6 = x[8] + x[0];
    let a7 = x[8] - x[0];
    let a8 = a0 + a2;
    let a9 = a0 - a2;
    let a10 = a0 - a6;
    let a11 = a2 - a6;
    let a12 = a8 + a6;
    let a13 = a1 - a3;
    let a14 = a13 + a7;
    let a15 = a3 + a7;
    let a16 = a1 - a7;
    let a17 = a1 + a3;
    let m0 = mul(a17, -c3);
    let m1 = mul(a16, -c0);
    let m2 = mul(a15, -c4);
    let m3 = mul(a14, -c1);
    let m4 = mul(a5, -c1);
    let m5 = mul(a11, -c6);
    let m6 = mul(a10, -c5);
    let m7 = mul(a9, -c2);
    let a18 = x[4] + a4;
    let a19 = 2 * x[4] - a4;
    let a20 = a19 + m5;
    let a21 = a19 - m5;
    let a22 = a19 + m6;
    let a23 = m4 + m2;
    let a24 = m4 - m2;
    let a25 = m4 + m1;
    y[0] = a18 + a12;
    y[2] = m0 - a25;
    y[4] = m7 - a20;
    y[6] = m3;
    y[8] = a21 - m6;
    y[10] = a24 - m1;
    y[12] = a12 - 2 * a18;
    y[14] = a23 + m0;
    y[16] = a22 + m7;
}

fn sdct_ii(x: &[i32;18]) -> [i32;18] {
    let mut y = [0;18];
    let mut tmp = [0;9];
    for i in 0..9 { tmp[i] = x[i]+x[17-i]; }
    fastsdct(&tmp,&mut y);
    for i in 0..9 { tmp[i] = mul(x[i]-x[17-i],SCALE9[i]); }
    fastsdct(&tmp,&mut y[1..]);
    for i in (3..18).step_by(2) { y[i] -= y[i-2]; }
    y
}

fn dct_iv(x: &[i32]) -> [i32;18] {
    let mut tmp = [0;18];
    for i in 0..18 { tmp[i] = mul(x[i],SCALE18[i]); }
    let mut y = sdct_ii(&tmp);
    y[0] /= 2;
    for i in 1..18 { y[i] = y[i]/2-y[i-1]; }
    y
}

fn imdct_l(x: &[i32], block: usize) -> [i32;36] {
    let tmp = dct_iv(x);
    let mut z = [0;36];
    for i in 0..36 {
        let v = match i {
            0..=8 => tmp[i+9],
            9..=26 => -tmp[26-i],
            _ => -tmp[i-27],
        };
        z[i] = match (block,i) {
            (1,18..=23) | (3,12..=17) => v,
            (1,24..=29) => mul(v,WINDOW_S[i-18]),
            (3,6..=11) => mul(v,WINDOW_S[i-6]),
            (1,30..=35) | (3,0..=5) => 0,
            _ => mul(v,WINDOW_L[i]),
        };
    }
    z
}

fn imdct_s(x: &[i32]) -> [i32;36] {
    let mut z = [0;36];
    for w in 0..3 {
        let mut y = [0;12];
        for i in 0..3 {
            for j in 0..6 {
                y[i] += mul(x[6*w+j],IMDCT[12*i+j]);
                y[i+6] += mul(x[6*w+j],IMDCT[12*i+6+j]);
            }
            y[5-i] = -y[i];
            y[11-i] = y[i+6];
        }
        for i in 0..12 { z[6+6*w+i] += mul(y[i],WINDOW_S[i]); }
    }
    z
}

pub(super) fn hybrid(x: &mut [i32;576], block: usize, mixed: bool,
                     overlap: &mut [[i32;18];32], out: &mut [[i32;32]]) {
    let lines = if block != 2 { 576 } else if mixed { 36 } else { 0 };
    for start in (18..lines).step_by(18) {
        for i in 0..8 {
            let a = x[start-1-i];
            let b = x[start+i];
            x[start-1-i] = mul(a,CS[i]) + mul(-b,CA[i]);
            x[start+i] = mul(b,CS[i]) + mul(a,CA[i]);
        }
    }
    let limit = x.iter().rposition(|&v| v != 0).map_or(2, |i| (1+i/18).max(2));
    for sb in 0..32 {
        let input = &x[18*sb..18*sb+18];
        let z = if sb >= limit { [0;36] }
            else if mixed && sb < 2 { imdct_l(input,0) }
            else if block == 2 { imdct_s(input) }
            else { imdct_l(input,block) };
        for i in 0..18 {
            let v = z[i]+overlap[sb][i];
            out[i][sb] = if (i & sb & 1) != 0 { -v } else { v };
            overlap[sb][i] = z[i+18];
        }
    }
}
