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
pub(super) const ROOT_TABLE: [i32;7] = [
    0x09837f05, 0x0b504f33, 0x0d744fcd, 0x10000000, 0x1306fe0a, 0x16a09e66,
    0x1ae89f99,
];
pub(super) const CS: [i32;8] = [
    0x0db84a81, 0x0e1b9d7f, 0x0f31adcf, 0x0fbba815, 0x0feda417, 0x0ffc8fc8,
    0x0fff964c, 0x0ffff8d3,
];
pub(super) const CA: [i32;8] = [
    -0x083b5fe7, -0x078c36d2, -0x05039814, -0x02e91dd1, -0x0183603a, -0x00a7cb87,
    -0x003a2847, -0x000f27b4,
];
pub(super) const WINDOW_L: [i32;36] = [
    0x00b2aa3e, 0x0216a2a2, 0x03768962, 0x04cfb0e2, 0x061f78aa, 0x07635284,
    0x0898c779, 0x09bd7ca0, 0x0acf37ad, 0x0bcbe352, 0x0cb19346, 0x0d7e8807,
    0x0e313245, 0x0ec835e8, 0x0f426cb5, 0x0f9ee890, 0x0fdcf549, 0x0ffc19fd,
    0x0ffc19fd, 0x0fdcf549, 0x0f9ee890, 0x0f426cb5, 0x0ec835e8, 0x0e313245,
    0x0d7e8807, 0x0cb19346, 0x0bcbe352, 0x0acf37ad, 0x09bd7ca0, 0x0898c779,
    0x07635284, 0x061f78aa, 0x04cfb0e2, 0x03768962, 0x0216a2a2, 0x00b2aa3e,
];
pub(super) const WINDOW_S: [i32;12] = [
    0x0216a2a2, 0x061f78aa, 0x09bd7ca0, 0x0cb19346, 0x0ec835e8, 0x0fdcf549,
    0x0fdcf549, 0x0ec835e8, 0x0cb19346, 0x09bd7ca0, 0x061f78aa, 0x0216a2a2,
];
pub(super) const IS_TABLE: [i32;7] = [
    0x00000000, 0x0361962f, 0x05db3d74, 0x08000000, 0x0a24c28c, 0x0c9e69d1,
    0x10000000,
];
pub(super) const IS_LSF_TABLE: [i32;30] = [
    0x0d744fcd, 0x0b504f33, 0x09837f05, 0x08000000, 0x06ba27e6, 0x05a8279a,
    0x04c1bf83, 0x04000000, 0x035d13f3, 0x02d413cd, 0x0260dfc1, 0x02000000,
    0x01ae89fa, 0x016a09e6, 0x01306fe1, 0x0b504f33, 0x08000000, 0x05a8279a,
    0x04000000, 0x02d413cd, 0x02000000, 0x016a09e6, 0x01000000, 0x00b504f3,
    0x00800000, 0x005a827a, 0x00400000, 0x002d413d, 0x00200000, 0x0016a09e,
];
pub(super) const SFLEN_TABLE: [usize;32] = [
    0, 0, 0, 1, 0, 2,
    0, 3, 3, 0, 1, 1,
    1, 2, 1, 3, 2, 1,
    2, 2, 2, 3, 3, 1,
    3, 2, 3, 3, 4, 2,
    4, 3,
];
pub(super) const NSFB_TABLE: [usize;72] = [
    6, 5, 5, 5, 9, 9,
    9, 9, 6, 9, 9, 9,
    6, 5, 7, 3, 9, 9,
    12, 6, 6, 9, 12, 6,
    11, 10, 0, 0, 18, 18,
    0, 0, 15, 18, 0, 0,
    7, 7, 7, 0, 12, 12,
    12, 0, 6, 15, 12, 0,
    6, 6, 6, 3, 12, 9,
    9, 6, 6, 12, 9, 6,
    8, 8, 5, 0, 15, 12,
    9, 0, 6, 18, 9, 0,
];
pub(super) const PRETAB: [usize;22] = [
    0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 1,
    1, 1, 1, 2, 2, 3,
    3, 3, 2, 0,
];
pub(super) const SFB_48000_LONG: [usize;22] = [
    4, 4, 4, 4, 4, 4,
    6, 6, 6, 8, 10, 12,
    16, 18, 22, 28, 34, 40,
    46, 54, 54, 192,
];
pub(super) const SFB_44100_LONG: [usize;22] = [
    4, 4, 4, 4, 4, 4,
    6, 6, 8, 8, 10, 12,
    16, 20, 24, 28, 34, 42,
    50, 54, 76, 158,
];
pub(super) const SFB_32000_LONG: [usize;22] = [
    4, 4, 4, 4, 4, 4,
    6, 6, 8, 10, 12, 16,
    20, 24, 30, 38, 46, 56,
    68, 84, 102, 26,
];
pub(super) const SFB_48000_SHORT: [usize;39] = [
    4, 4, 4, 4, 4, 4,
    4, 4, 4, 4, 4, 4,
    6, 6, 6, 6, 6, 6,
    10, 10, 10, 12, 12, 12,
    14, 14, 14, 16, 16, 16,
    20, 20, 20, 26, 26, 26,
    66, 66, 66,
];
pub(super) const SFB_44100_SHORT: [usize;39] = [
    4, 4, 4, 4, 4, 4,
    4, 4, 4, 4, 4, 4,
    6, 6, 6, 8, 8, 8,
    10, 10, 10, 12, 12, 12,
    14, 14, 14, 18, 18, 18,
    22, 22, 22, 30, 30, 30,
    56, 56, 56,
];
pub(super) const SFB_32000_SHORT: [usize;39] = [
    4, 4, 4, 4, 4, 4,
    4, 4, 4, 4, 4, 4,
    6, 6, 6, 8, 8, 8,
    12, 12, 12, 16, 16, 16,
    20, 20, 20, 26, 26, 26,
    34, 34, 34, 42, 42, 42,
    12, 12, 12,
];
pub(super) const SFB_48000_MIXED: [usize;38] = [
    4, 4, 4, 4, 4, 4,
    6, 6, 4, 4, 4, 6,
    6, 6, 6, 6, 6, 10,
    10, 10, 12, 12, 12, 14,
    14, 14, 16, 16, 16, 20,
    20, 20, 26, 26, 26, 66,
    66, 66,
];
pub(super) const SFB_44100_MIXED: [usize;38] = [
    4, 4, 4, 4, 4, 4,
    6, 6, 4, 4, 4, 6,
    6, 6, 8, 8, 8, 10,
    10, 10, 12, 12, 12, 14,
    14, 14, 18, 18, 18, 22,
    22, 22, 30, 30, 30, 56,
    56, 56,
];
pub(super) const SFB_32000_MIXED: [usize;38] = [
    4, 4, 4, 4, 4, 4,
    6, 6, 4, 4, 4, 6,
    6, 6, 8, 8, 8, 12,
    12, 12, 16, 16, 16, 20,
    20, 20, 26, 26, 26, 34,
    34, 34, 42, 42, 42, 12,
    12, 12,
];
pub(super) const SFB_24000_LONG: [usize;22] = [
    6, 6, 6, 6, 6, 6,
    8, 10, 12, 14, 16, 18,
    22, 26, 32, 38, 46, 54,
    62, 70, 76, 36,
];
pub(super) const SFB_22050_LONG: [usize;22] = [
    6, 6, 6, 6, 6, 6,
    8, 10, 12, 14, 16, 20,
    24, 28, 32, 38, 46, 52,
    60, 68, 58, 54,
];
pub(super) const SFB_24000_SHORT: [usize;39] = [
    4, 4, 4, 4, 4, 4,
    4, 4, 4, 6, 6, 6,
    8, 8, 8, 10, 10, 10,
    12, 12, 12, 14, 14, 14,
    18, 18, 18, 24, 24, 24,
    32, 32, 32, 44, 44, 44,
    12, 12, 12,
];
pub(super) const SFB_22050_SHORT: [usize;39] = [
    4, 4, 4, 4, 4, 4,
    4, 4, 4, 6, 6, 6,
    6, 6, 6, 8, 8, 8,
    10, 10, 10, 14, 14, 14,
    18, 18, 18, 26, 26, 26,
    32, 32, 32, 42, 42, 42,
    18, 18, 18,
];
pub(super) const SFB_16000_SHORT: [usize;39] = [
    4, 4, 4, 4, 4, 4,
    4, 4, 4, 6, 6, 6,
    8, 8, 8, 10, 10, 10,
    12, 12, 12, 14, 14, 14,
    18, 18, 18, 24, 24, 24,
    30, 30, 30, 40, 40, 40,
    18, 18, 18,
];
pub(super) const SFB_24000_MIXED: [usize;36] = [
    6, 6, 6, 6, 6, 6,
    6, 6, 6, 8, 8, 8,
    10, 10, 10, 12, 12, 12,
    14, 14, 14, 18, 18, 18,
    24, 24, 24, 32, 32, 32,
    44, 44, 44, 12, 12, 12,
];
pub(super) const SFB_22050_MIXED: [usize;36] = [
    6, 6, 6, 6, 6, 6,
    6, 6, 6, 6, 6, 6,
    8, 8, 8, 10, 10, 10,
    14, 14, 14, 18, 18, 18,
    26, 26, 26, 32, 32, 32,
    42, 42, 42, 18, 18, 18,
];
pub(super) const SFB_16000_MIXED: [usize;36] = [
    6, 6, 6, 6, 6, 6,
    6, 6, 6, 8, 8, 8,
    10, 10, 10, 12, 12, 12,
    14, 14, 14, 18, 18, 18,
    24, 24, 24, 30, 30, 30,
    40, 40, 40, 18, 18, 18,
];
pub(super) const SFB_8000_LONG: [usize;22] = [
    12, 12, 12, 12, 12, 12,
    16, 20, 24, 28, 32, 40,
    48, 56, 64, 76, 90, 2,
    2, 2, 2, 2,
];
pub(super) const SFB_8000_SHORT: [usize;39] = [
    8, 8, 8, 8, 8, 8,
    8, 8, 8, 12, 12, 12,
    16, 16, 16, 20, 20, 20,
    24, 24, 24, 28, 28, 28,
    36, 36, 36, 2, 2, 2,
    2, 2, 2, 2, 2, 2,
    26, 26, 26,
];
pub(super) const SFB_8000_MIXED: [usize;39] = [
    12, 12, 12, 4, 4, 4,
    8, 8, 8, 12, 12, 12,
    16, 16, 16, 20, 20, 20,
    24, 24, 24, 28, 28, 28,
    36, 36, 36, 2, 2, 2,
    2, 2, 2, 2, 2, 2,
    26, 26, 26,
];
use SFB_22050_LONG as SFB_16000_LONG;
use SFB_16000_LONG as SFB_12000_LONG;
use SFB_12000_LONG as SFB_11025_LONG;
use SFB_16000_SHORT as SFB_12000_SHORT;
use SFB_12000_SHORT as SFB_11025_SHORT;
use SFB_16000_MIXED as SFB_12000_MIXED;
use SFB_12000_MIXED as SFB_11025_MIXED;
pub(super) const WIDTHS: [[&[usize];3];9] = [
    [&SFB_48000_LONG, &SFB_48000_SHORT, &SFB_48000_MIXED],
    [&SFB_44100_LONG, &SFB_44100_SHORT, &SFB_44100_MIXED],
    [&SFB_32000_LONG, &SFB_32000_SHORT, &SFB_32000_MIXED],
    [&SFB_24000_LONG, &SFB_24000_SHORT, &SFB_24000_MIXED],
    [&SFB_22050_LONG, &SFB_22050_SHORT, &SFB_22050_MIXED],
    [&SFB_16000_LONG, &SFB_16000_SHORT, &SFB_16000_MIXED],
    [&SFB_12000_LONG, &SFB_12000_SHORT, &SFB_12000_MIXED],
    [&SFB_11025_LONG, &SFB_11025_SHORT, &SFB_11025_MIXED],
    [&SFB_8000_LONG, &SFB_8000_SHORT, &SFB_8000_MIXED],
];
pub(super) const SCALE9: [i32;9] = [
    0x1fe0d3b4, 0x1ee8dd47, 0x1d007930, 0x1a367e59, 0x16a09e66, 0x125abcf8,
    0x0d8616bc, 0x08483ee1, 0x02c9fad7,
];
pub(super) const SCALE18: [i32;18] = [
    0x1ff833fa, 0x1fb9ea93, 0x1f3dd120, 0x1e84d969, 0x1d906bcf, 0x1c62648b,
    0x1afd100f, 0x1963268b, 0x1797c6a4, 0x159e6f5b, 0x137af940, 0x11318ef3,
    0x0ec6a507, 0x0c3ef153, 0x099f61c5, 0x06ed12c5, 0x042d4544, 0x0165547c,
];

