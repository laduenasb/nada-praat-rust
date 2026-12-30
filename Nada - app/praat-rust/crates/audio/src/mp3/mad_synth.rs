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
 * $Id: synth.c,v 1.25 2004/01/23 09:41:33 rob Exp $
 */
//! external/mp3/mad_synth.c
use super::{mad_d::D, mul};

type Bank = [[i32; 8]; 16];

fn dct32(input: &[i32; 32], slot: usize, lo: &mut Bank, hi: &mut Bank) {
    let t0 = input[0] + input[31];
    let t16 = mul(input[0] - input[31], 0x0ffb10f2);
    let t1 = input[15] + input[16];
    let t17 = mul(input[15] - input[16], 0x00c8fb30);
    let t41 = t16 + t17;
    let t59 = mul(t16 - t17, 0x0fec46d2);
    let t33 = t0 + t1;
    let t50 = mul(t0 - t1, 0x0fec46d2);
    let t2 = input[7] + input[24];
    let t18 = mul(input[7] - input[24], 0x0bdaef91);
    let t3 = input[8] + input[23];
    let t19 = mul(input[8] - input[23], 0x0abeb49a);
    let t42 = t18 + t19;
    let t60 = mul(t18 - t19, 0x01917a6c);
    let t34 = t2 + t3;
    let t51 = mul(t2 - t3, 0x01917a6c);
    let t4 = input[3] + input[28];
    let t20 = mul(input[3] - input[28], 0x0f109082);
    let t5 = input[12] + input[19];
    let t21 = mul(input[12] - input[19], 0x0563e69d);
    let t43 = t20 + t21;
    let t61 = mul(t20 - t21, 0x0c5e4036);
    let t35 = t4 + t5;
    let t52 = mul(t4 - t5, 0x0c5e4036);
    let t6 = input[4] + input[27];
    let t22 = mul(input[4] - input[27], 0x0e76bd7a);
    let t7 = input[11] + input[20];
    let t23 = mul(input[11] - input[20], 0x06d74402);
    let t44 = t22 + t23;
    let t62 = mul(t22 - t23, 0x0a267993);
    let t36 = t6 + t7;
    let t53 = mul(t6 - t7, 0x0a267993);
    let t8 = input[1] + input[30];
    let t24 = mul(input[1] - input[30], 0x0fd3aac0);
    let t9 = input[14] + input[17];
    let t25 = mul(input[14] - input[17], 0x0259020e);
    let t45 = t24 + t25;
    let t63 = mul(t24 - t25, 0x0f4fa0ab);
    let t37 = t8 + t9;
    let t54 = mul(t8 - t9, 0x0f4fa0ab);
    let t10 = input[6] + input[25];
    let t26 = mul(input[6] - input[25], 0x0cd9f024);
    let t11 = input[9] + input[22];
    let t27 = mul(input[9] - input[22], 0x0987fbfe);
    let t46 = t26 + t27;
    let t64 = mul(t26 - t27, 0x04a5018c);
    let t38 = t10 + t11;
    let t55 = mul(t10 - t11, 0x04a5018c);
    let t12 = input[2] + input[29];
    let t28 = mul(input[2] - input[29], 0x0f853f7e);
    let t13 = input[13] + input[18];
    let t29 = mul(input[13] - input[18], 0x03e33f2f);
    let t47 = t28 + t29;
    let t65 = mul(t28 - t29, 0x0e1c5979);
    let t39 = t12 + t13;
    let t56 = mul(t12 - t13, 0x0e1c5979);
    let t14 = input[5] + input[26];
    let t30 = mul(input[5] - input[26], 0x0db941a3);
    let t15 = input[10] + input[21];
    let t31 = mul(input[10] - input[21], 0x0839c3cd);
    let t48 = t30 + t31;
    let t66 = mul(t30 - t31, 0x078ad74e);
    let t40 = t14 + t15;
    let t57 = mul(t14 - t15, 0x078ad74e);
    let t69 = t33 + t34;
    let t89 = mul(t33 - t34, 0x0fb14be8);
    let t70 = t35 + t36;
    let t90 = mul(t35 - t36, 0x031f1708);
    let t71 = t37 + t38;
    let t91 = mul(t37 - t38, 0x0d4db315);
    let t72 = t39 + t40;
    let t92 = mul(t39 - t40, 0x08e39d9d);
    let t73 = t41 + t42;
    let t94 = mul(t41 - t42, 0x0fb14be8);
    let t74 = t43 + t44;
    let t95 = mul(t43 - t44, 0x031f1708);
    let t75 = t45 + t46;
    let t96 = mul(t45 - t46, 0x0d4db315);
    let t76 = t47 + t48;
    let t97 = mul(t47 - t48, 0x08e39d9d);
    let t78 = t50 + t51;
    let t100 = mul(t50 - t51, 0x0fb14be8);
    let t79 = t52 + t53;
    let t101 = mul(t52 - t53, 0x031f1708);
    let t80 = t54 + t55;
    let t102 = mul(t54 - t55, 0x0d4db315);
    let t81 = t56 + t57;
    let t103 = mul(t56 - t57, 0x08e39d9d);
    let t83 = t59 + t60;
    let t106 = mul(t59 - t60, 0x0fb14be8);
    let t84 = t61 + t62;
    let t107 = mul(t61 - t62, 0x031f1708);
    let t85 = t63 + t64;
    let t108 = mul(t63 - t64, 0x0d4db315);
    let t86 = t65 + t66;
    let t109 = mul(t65 - t66, 0x08e39d9d);
    let t113 = t69 + t70;
    let t114 = t71 + t72;
    hi[15][slot] = t113 + t114;
    lo[0][slot] = mul(t113 - t114, 0x0b504f33);
    let t115 = t73 + t74;
    let t116 = t75 + t76;
    let t32 = t115 + t116;
    hi[14][slot] = t32;
    let t118 = t78 + t79;
    let t119 = t80 + t81;
    let t58 = t118 + t119;
    hi[13][slot] = t58;
    let t121 = t83 + t84;
    let t122 = t85 + t86;
    let t67 = t121 + t122;
    let t49 = (t67 * 2) - t32;
    hi[12][slot] = t49;
    let t125 = t89 + t90;
    let t126 = t91 + t92;
    let t93 = t125 + t126;
    hi[11][slot] = t93;
    let t128 = t94 + t95;
    let t129 = t96 + t97;
    let t98 = t128 + t129;
    let t68 = (t98 * 2) - t49;
    hi[10][slot] = t68;
    let t132 = t100 + t101;
    let t133 = t102 + t103;
    let t104 = t132 + t133;
    let t82 = (t104 * 2) - t58;
    hi[9][slot] = t82;
    let t136 = t106 + t107;
    let t137 = t108 + t109;
    let t110 = t136 + t137;
    let t87 = (t110 * 2) - t67;
    let t77 = (t87 * 2) - t68;
    hi[8][slot] = t77;
    let t141 = mul(t69 - t70, 0x0ec835e8);
    let t142 = mul(t71 - t72, 0x061f78aa);
    let t143 = t141 + t142;
    hi[7][slot] = t143;
    lo[8][slot] = (mul(t141 - t142, 0x0b504f33) * 2) - t143;
    let t144 = mul(t73 - t74, 0x0ec835e8);
    let t145 = mul(t75 - t76, 0x061f78aa);
    let t146 = t144 + t145;
    let t88 = (t146 * 2) - t77;
    hi[6][slot] = t88;
    let t148 = mul(t78 - t79, 0x0ec835e8);
    let t149 = mul(t80 - t81, 0x061f78aa);
    let t150 = t148 + t149;
    let t105 = (t150 * 2) - t82;
    hi[5][slot] = t105;
    let t152 = mul(t83 - t84, 0x0ec835e8);
    let t153 = mul(t85 - t86, 0x061f78aa);
    let t154 = t152 + t153;
    let t111 = (t154 * 2) - t87;
    let t99 = (t111 * 2) - t88;
    hi[4][slot] = t99;
    let t157 = mul(t89 - t90, 0x0ec835e8);
    let t158 = mul(t91 - t92, 0x061f78aa);
    let t159 = t157 + t158;
    let t127 = (t159 * 2) - t93;
    hi[3][slot] = t127;
    let t160 = (mul(t125 - t126, 0x0b504f33) * 2) - t127;
    lo[4][slot] = t160;
    lo[12][slot] = (((mul(t157 - t158, 0x0b504f33) * 2) - t159) * 2) - t160;
    let t161 = mul(t94 - t95, 0x0ec835e8);
    let t162 = mul(t96 - t97, 0x061f78aa);
    let t163 = t161 + t162;
    let t130 = (t163 * 2) - t98;
    let t112 = (t130 * 2) - t99;
    hi[2][slot] = t112;
    let t164 = (mul(t128 - t129, 0x0b504f33) * 2) - t130;
    let t166 = mul(t100 - t101, 0x0ec835e8);
    let t167 = mul(t102 - t103, 0x061f78aa);
    let t168 = t166 + t167;
    let t134 = (t168 * 2) - t104;
    let t120 = (t134 * 2) - t105;
    hi[1][slot] = t120;
    let t135 = (mul(t118 - t119, 0x0b504f33) * 2) - t120;
    lo[2][slot] = t135;
    let t169 = (mul(t132 - t133, 0x0b504f33) * 2) - t134;
    let t151 = (t169 * 2) - t135;
    lo[6][slot] = t151;
    let t170 = (((mul(t148 - t149, 0x0b504f33) * 2) - t150) * 2) - t151;
    lo[10][slot] = t170;
    lo[14][slot] = (((((mul(t166 - t167, 0x0b504f33) * 2) - t168) * 2) - t169) * 2) - t170;
    let t171 = mul(t106 - t107, 0x0ec835e8);
    let t172 = mul(t108 - t109, 0x061f78aa);
    let t173 = t171 + t172;
    let t138 = (t173 * 2) - t110;
    let t123 = (t138 * 2) - t111;
    let t139 = (mul(t121 - t122, 0x0b504f33) * 2) - t123;
    let t117 = (t123 * 2) - t112;
    hi[0][slot] = t117;
    let t124 = (mul(t115 - t116, 0x0b504f33) * 2) - t117;
    lo[1][slot] = t124;
    let t131 = (t139 * 2) - t124;
    lo[3][slot] = t131;
    let t140 = (t164 * 2) - t131;
    lo[5][slot] = t140;
    let t174 = (mul(t136 - t137, 0x0b504f33) * 2) - t138;
    let t155 = (t174 * 2) - t139;
    let t147 = (t155 * 2) - t140;
    lo[7][slot] = t147;
    let t156 = (((mul(t144 - t145, 0x0b504f33) * 2) - t146) * 2) - t147;
    lo[9][slot] = t156;
    let t175 = (((mul(t152 - t153, 0x0b504f33) * 2) - t154) * 2) - t155;
    let t165 = (t175 * 2) - t156;
    lo[11][slot] = t165;
    let t176 = (((((mul(t161 - t162, 0x0b504f33) * 2) - t163) * 2) - t164) * 2) - t165;
    lo[13][slot] = t176;
    lo[15][slot] = (((((((mul(t171 - t172, 0x0b504f33) * 2) - t173) * 2) - t174) * 2) - t175) * 2) - t176;
}

/// synth_full con FPM_64BIT. PRESHIFT aplica 12 bits a D, cada ML usa 16.
#[derive(Default)]
pub(super) struct Synth {
    lo: [Bank; 2],
    hi: [Bank; 2],
    phase: usize,
}

fn product(x: i32, y: i32) -> i32 {
    ((x as i64 * y as i64) >> 16) as i32
}

impl Synth {
    pub fn full(&mut self, input: &[i32;32]) -> [i32;32] {
        let p = self.phase;
        let parity = p & 1;
        dct32(input, p >> 1, &mut self.lo[parity], &mut self.hi[parity]);
        let pe = p & !1;
        let po = ((p+15) & 15) | 1;
        let fe = &self.lo[parity];
        let fx = &self.lo[parity^1];
        let fo = &self.hi[parity^1];
        let mut pcm = [0i32;32];
        for i in 0..8 {
            let j = (16-2*i)%16;
            pcm[0] += product(fe[0][i],D[0][pe+j]) - product(fx[0][i],D[0][po+j]);
            for sb in 1..16 {
                let d = &D[sb];
                pcm[sb] += product(fe[sb][i],d[pe+j]) - product(fo[sb-1][i],d[po+j]);
                pcm[32-sb] += product(fe[sb][i],d[15+2*i-pe]) + product(fo[sb-1][i],d[15+2*i-po]);
            }
            pcm[16] -= product(fo[15][i],D[16][po+j]);
        }
        self.phase = (p+1)%16;
        pcm
    }
}
