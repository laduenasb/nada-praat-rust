// external/lame/fft.c y fft.h — Praat 7.0.04
/*
** FFT and FHT routines
**  Copyright 1988, 1993; Ron Mayer
**      Copyright (c) 1999-2000 Takehiro Tominaga
**
**  fht(fz,n);
**      Does a hartley transform of "n" points in the array "fz".
**
** NOTE: This routine uses at least 2 patented algorithms, and may be
**       under the restrictions of a bunch of different organizations.
**       Although I wrote it completely myself; it is kind of a derivative
**       of a routine I once authored and released under the GPL, so it
**       may fall under the free software foundation's restrictions;
**       it was worked on as a Stanford Univ project, so they claim
**       some rights to it; it was further optimized at work here, so
**       I think this company claims parts of it.  The patents are
**       held by R. Bracewell (the FHT algorithm) and O. Buneman (the
**       trig generator), both at Stanford Univ.
**       If it were up to me, I'd say go do whatever you want with it;
**       but it would be polite to give credit to the following people
**       if you use this anywhere:
**           Euler     - probable inventor of the fourier transform.
**           Gauss     - probable inventor of the FFT.
**           Hartley   - probable inventor of the hartley transform.
**           Buneman   - for a really cool trig generator
**           Mayer(me) - for authoring this particular version and
**                       including all the optimizations in one package.
**       Thanks,
**       Ron Mayer; mayer@acuson.com
** and added some optimization by
**           Mather    - idea of using lookup table
**           Takehiro  - some dirty hack for speed up
*/
/* $Id: fft.c,v 1.39 2017/09/06 15:07:29 robert Exp $ */
/*
 * Fast Fourier Transform include file
 * Copyright (c) 2000 Mark Taylor
 *
 * This library is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Library General Public
 * License as published by the Free Software Foundation; either
 * version 2 of the License, or (at your option) any later version.
 *
 * This library is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * Library General Public License for more details.
 *
 * You should have received a copy of the GNU Library General Public
 * License along with this library; if not, write to the
 * Free Software Foundation, Inc., 59 Temple Place - Suite 330,
 * Boston, MA 02111-1307, USA.
 */
#![allow(non_upper_case_globals)]
use super::tipos::*;
#[allow(unused_imports)]
use super::tables;

const TRI_SIZE: usize = 5 - 1;
const costab: [FLOAT; TRI_SIZE * 2] = [
    9.238795325112867e-01f64 as FLOAT, 3.826834323650898e-01f64 as FLOAT,
    9.951847266721969e-01f64 as FLOAT, 9.801714032956060e-02f64 as FLOAT,
    9.996988186962042e-01f64 as FLOAT, 2.454122852291229e-02f64 as FLOAT,
    9.999811752826011e-01f64 as FLOAT, 6.135884649154475e-03f64 as FLOAT,
];

pub fn fht(fz: &mut [FLOAT], n: i32) {
    // LAME pasa la mitad del tamaño por la convención de 3DNow!
    let n = n.wrapping_shl(1) as usize;
    let mut k4 = 4;
    for tri in costab.chunks_exact(2) {
        let kx = k4 >> 1;
        let k1 = k4;
        let k2 = k4 << 1;
        let k3 = k2 + k1;
        k4 = k2 << 1;
        for fi in (0..n).step_by(k4) {
            let gi = fi + kx;
            let f1 = fz[fi] - fz[fi+k1];
            let f0 = fz[fi] + fz[fi+k1];
            let f3 = fz[fi+k2] - fz[fi+k3];
            let f2 = fz[fi+k2] + fz[fi+k3];
            fz[fi+k2] = f0 - f2;
            fz[fi] = f0 + f2;
            fz[fi+k3] = f1 - f3;
            fz[fi+k1] = f1 + f3;
            let f1 = fz[gi] - fz[gi+k1];
            let f0 = fz[gi] + fz[gi+k1];
            let f3 = (SQRT2 * fz[gi+k3] as f64) as FLOAT;
            let f2 = (SQRT2 * fz[gi+k2] as f64) as FLOAT;
            fz[gi+k2] = f0 - f2;
            fz[gi] = f0 + f2;
            fz[gi+k3] = f1 - f3;
            fz[gi+k1] = f1 + f3;
        }
        let mut c1 = tri[0];
        let mut s1 = tri[1];
        for i in 1..kx {
            let c2 = 1.0 - (2.0 * s1) * s1;
            let s2 = (2.0 * s1) * c1;
            for base in (0..n).step_by(k4) {
                let fi = base + i;
                let gi = base + k1 - i;
                let b = s2 * fz[fi+k1] - c2 * fz[gi+k1];
                let a = c2 * fz[fi+k1] + s2 * fz[gi+k1];
                let f1 = fz[fi] - a;
                let f0 = fz[fi] + a;
                let g1 = fz[gi] - b;
                let g0 = fz[gi] + b;
                let b = s2 * fz[fi+k3] - c2 * fz[gi+k3];
                let a = c2 * fz[fi+k3] + s2 * fz[gi+k3];
                let f3 = fz[fi+k2] - a;
                let f2 = fz[fi+k2] + a;
                let g3 = fz[gi+k2] - b;
                let g2 = fz[gi+k2] + b;
                let b = s1 * f2 - c1 * g3;
                let a = c1 * f2 + s1 * g3;
                fz[fi+k2] = f0 - a;
                fz[fi] = f0 + a;
                fz[gi+k3] = g1 - b;
                fz[gi+k1] = g1 + b;
                let b = c1 * g2 - s1 * f3;
                let a = s1 * g2 + c1 * f3;
                fz[gi+k2] = g0 - a;
                fz[gi] = g0 + a;
                fz[fi+k3] = f1 - b;
                fz[fi+k1] = f1 + b;
            }
            let c2 = c1;
            c1 = c2 * tri[0] - s1 * tri[1];
            s1 = c2 * tri[1] + s1 * tri[0];
        }
        if k4 >= n { break; }
    }
}

const rv_tbl: [u8; 128] = {
    let mut rv = [0; 128];
    let mut i = 0;
    while i < 128 {
        rv[i] = (i as u8).reverse_bits();
        i += 1;
    }
    rv
};

#[inline]
fn mariposa(x: &mut [FLOAT], f0: FLOAT, w1: FLOAT, f2: FLOAT, w3: FLOAT) {
    let f1 = f0 - w1;
    let f0 = f0 + w1;
    let f3 = f2 - w3;
    let f2 = f2 + w3;
    x[0] = f0 + f2;
    x[2] = f0 - f2;
    x[1] = f1 + f3;
    x[3] = f1 - f3;
}

pub fn fft_short(gfc: &lame_internal_flags, x_real: &mut [[FLOAT; BLKSIZE_s]],
                 chn: i32, buffer: &[&[sample_t]]) -> Result<(), lame_errorcodes_t> {
    let window_s = &gfc.cd_psy.as_ref().ok_or(LAME_INTERNALERROR)?.window_s;
    let transform = gfc.fft_fht.ok_or(LAME_INTERNALERROR)?;
    let data = buffer.get(chn as usize).ok_or(LAME_INTERNALERROR)?;
    if x_real.len() < 3 || data.len() < 576 + BLKSIZE_s { return Err(LAME_INTERNALERROR); }
    for b in 0..3 {
        let x = &mut x_real[b];
        let k = (576 / 3) * (b + 1);
        for j in (0..BLKSIZE_s / 8).rev() {
            let i = rv_tbl[j << 2] as usize;
            for p in 0..2 {
                let i = i + p;
                mariposa(&mut x[4*j + p*(BLKSIZE_s/2)..],
                    window_s[i] * data[i+k],
                    window_s[0x7f-i] * data[i+k+0x80],
                    window_s[i+0x40] * data[i+k+0x40],
                    window_s[0x3f-i] * data[i+k+0xc0]);
            }
        }
        transform(x, (BLKSIZE_s / 2) as i32);
    }
    Ok(())
}

pub fn fft_long(gfc: &lame_internal_flags, x: &mut [FLOAT],
                chn: i32, buffer: &[&[sample_t]]) -> Result<(), lame_errorcodes_t> {
    let window = &gfc.cd_psy.as_ref().ok_or(LAME_INTERNALERROR)?.window;
    let transform = gfc.fft_fht.ok_or(LAME_INTERNALERROR)?;
    let data = buffer.get(chn as usize).ok_or(LAME_INTERNALERROR)?;
    if x.len() < BLKSIZE || data.len() < BLKSIZE { return Err(LAME_INTERNALERROR); }
    let ml = |i: usize| window[i] * data[i];
    for jj in (0..BLKSIZE / 8).rev() {
        let i = rv_tbl[jj] as usize;
        for p in 0..2 {
            let i = i + p;
            mariposa(&mut x[4*jj + p*(BLKSIZE/2)..],
                ml(i), ml(i+0x200), ml(i+0x100), ml(i+0x300));
        }
    }
    transform(x, (BLKSIZE / 2) as i32);
    Ok(())
}

pub fn init_fft(gfc: &mut lame_internal_flags) -> Result<(), lame_errorcodes_t> {
    let psy = gfc.cd_psy.as_mut().ok_or(LAME_INTERNALERROR)?;
    // Ventana de Blackman.
    for i in 0..BLKSIZE {
        psy.window[i] = (0.42 - 0.5 * (2.0 * PI * (i as f64 + 0.5) / BLKSIZE as f64).cos()
            + 0.08 * (4.0 * PI * (i as f64 + 0.5) / BLKSIZE as f64).cos()) as FLOAT;
    }
    for i in 0..BLKSIZE_s / 2 {
        psy.window_s[i] = (0.5 * (1.0 - (2.0 * PI * (i as f64 + 0.5) / BLKSIZE_s as f64).cos())) as FLOAT;
    }
    gfc.fft_fht = Some(fht);
    Ok(())
}
