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
 * $Id: imdct_s.dat,v 1.8 2004/01/23 09:41:32 rob Exp $
 */
//! external/mp3/mad_imdct_s.dat
pub(super) const IMDCT: [i32;36] = [
    0x09bd7ca0, -0x0ec835e8, -0x0216a2a2, 0x0fdcf549, -0x061f78aa, -0x0cb19346,
    -0x0cb19346, 0x061f78aa, 0x0fdcf549, 0x0216a2a2, -0x0ec835e8, -0x09bd7ca0,
    0x061f78aa, -0x0ec835e8, 0x0ec835e8, -0x061f78aa, -0x061f78aa, 0x0ec835e8,
    -0x0ec835e8, -0x061f78aa, 0x061f78aa, 0x0ec835e8, 0x0ec835e8, 0x061f78aa,
    0x0216a2a2, -0x061f78aa, 0x09bd7ca0, -0x0cb19346, 0x0ec835e8, -0x0fdcf549,
    -0x0fdcf549, -0x0ec835e8, -0x0cb19346, -0x09bd7ca0, -0x061f78aa, -0x0216a2a2,
];

