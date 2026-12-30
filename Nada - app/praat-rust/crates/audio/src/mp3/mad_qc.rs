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
 * $Id: qc_table.dat,v 1.7 2004/01/23 09:41:32 rob Exp $
 */
//! external/mp3/mad_qc_table.dat
pub(super) const QC: [(usize,usize,usize,i32,i32);17] = [
    (3, 2, 5, 0x15555555, 0x08000000),
    (5, 3, 7, 0x1999999a, 0x08000000),
    (7, 0, 3, 0x12492492, 0x04000000),
    (9, 4, 10, 0x1c71c71c, 0x08000000),
    (15, 0, 4, 0x11111111, 0x02000000),
    (31, 0, 5, 0x10842108, 0x01000000),
    (63, 0, 6, 0x10410410, 0x00800000),
    (127, 0, 7, 0x10204081, 0x00400000),
    (255, 0, 8, 0x10101010, 0x00200000),
    (511, 0, 9, 0x10080402, 0x00100000),
    (1023, 0, 10, 0x10040100, 0x00080000),
    (2047, 0, 11, 0x10020040, 0x00040000),
    (4095, 0, 12, 0x10010010, 0x00020000),
    (8191, 0, 13, 0x10008004, 0x00010000),
    (16383, 0, 14, 0x10004001, 0x00008000),
    (32767, 0, 15, 0x10002000, 0x00004000),
    (65535, 0, 16, 0x10001000, 0x00002000),
];
