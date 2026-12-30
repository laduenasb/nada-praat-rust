/* melder_audiofiles.cpp
 *
 * Copyright (C) 1992-2008,2010-2019,2021,2023-2026 Paul Boersma & David Weenink, 2007 Erez Volk (for FLAC)
 *
 * This code is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 3 of the License, or (at
 * your option) any later version.
 *
 * This code is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
 * See the GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this work. If not, see <http://www.gnu.org/licenses/>.
 */
// Praat 7.0.04, melder/melder_audiofiles.cpp
fn main(){
    let args:Vec<_>=std::env::args().collect();
    let data=std::fs::read(&args[1]).unwrap();
    let start:usize=args[2].parse().unwrap();
    let channels=args[3].parse().unwrap();
    let samples=args[4].parse().unwrap();
    match praat_audio::read_polyphone_file(&data[start..],channels,samples){
        Ok(x)=>for v in x {println!("{:016x}",v.to_bits());},
        Err(e)=>{eprintln!("{e}");std::process::exit(1)}
    }
}
