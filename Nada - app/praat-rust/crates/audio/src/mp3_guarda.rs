/* Sound_extensions.cpp
 *
 * Copyright (C) 1993-2023 David Weenink, 2017,2024-2026 Paul Boersma
 *
 * This code is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 3 of the License, or (at
 * your option) any later version.
 *
 * This code is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this work. If not, see <http://www.gnu.org/licenses/>.
 */
//! Praat 7.0.04, dwtools/Sound_extensions.cpp: Sound_saveAsMP3File y Sound_saveAsMP3File_VBR. Devuelven los bytes; el archivo lo escribe quien llama.
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use crate::lame::{lame::*, set_get::*, tipos::*};
use praat_melder::{throw, R};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum kSoundToMP3Encoding { ABR = 1, CBR = 2, VBR = 3 }

fn prepara(dx: f64, z: &[&[f64]]) -> R<lame_t> {
    let samplingFrequency = (1.0 / dx) as i64 as i32;
    if z.len() > 2 { return throw("Your sound should not have more than two channels.") }
    let mut encoderSettings = lame_init();
    lame_set_num_channels(&mut encoderSettings, z.len() as i32);
    lame_set_in_samplerate(&mut encoderSettings, samplingFrequency);
    lame_set_out_samplerate(&mut encoderSettings, samplingFrequency);
    Ok(encoderSettings)
}
fn codifica(mut encoderSettings: lame_t, z: &[&[f64]]) -> R<Vec<u8>> {
    if lame_init_params(&mut encoderSettings) < 0 { return throw("Some of the parameter do not combine. ") }
    const mp3bufferSize: usize = 262144;   // 2^18: large enough, we don't use album art pictures
    let mut mp3buffer = vec![0u8; mp3bufferSize];
    let mut salida = Vec::new();
    // We do not need to write an id3v2 tag
    let nx = z[0].len();
    let paso = lame_get_maximum_number_of_samples(&encoderSettings, mp3bufferSize) as usize;
    let mut pos = 0;
    loop {
        // Sound_saveAsMP3File no recorta el último paso y C lee entonces detrás del sonido; aquí se recorta en las dos, como en Sound_saveAsMP3File_VBR.
        let n = paso.min(nx - pos);
        let bytes = lame_encode_buffer_ieee_double(&mut encoderSettings, Some(&z[0][pos..]), z.get(1).map(|r| &r[pos..]), n as i32, &mut mp3buffer, mp3bufferSize as i32);
        if bytes < 0 { return throw(format!("MP3 internal error ({bytes},).")) }
        salida.extend_from_slice(&mp3buffer[..bytes as usize]);
        pos += n;
        if pos >= nx { break }
    }
    let bytes = lame_encode_flush(&mut encoderSettings, &mut mp3buffer, mp3bufferSize as i32);
    if bytes > 0 { salida.extend_from_slice(&mp3buffer[..bytes as usize]) }
    lame_close(&mut encoderSettings);
    Ok(salida)
}

/// Sound_saveAsMP3File: z es una fila de muestras por canal.
pub fn Sound_saveAsMP3File(dx: f64, z: &[&[f64]], mp3Encoding: kSoundToMP3Encoding, kbitsPerSecond: i64) -> R<Vec<u8>> {
    if !(8..=320).contains(&kbitsPerSecond) { return throw("The number of kilo bits per second should be in the interval [8, 320].") }
    let mut encoderSettings = prepara(dx, z)?;
    let vbrMode = match mp3Encoding { kSoundToMP3Encoding::CBR => vbr_mode::vbr_off, kSoundToMP3Encoding::ABR => vbr_mode::vbr_abr, kSoundToMP3Encoding::VBR => vbr_mode::vbr_mtrh };
    if lame_set_VBR(&mut encoderSettings, vbrMode) != 0 { return throw("Error setting bit rate mode.") }
    lame_set_VBR_max_bitrate_kbps(&mut encoderSettings, kbitsPerSecond as i32);
    codifica(encoderSettings, z)
}
/// Sound_saveAsMP3File_VBR: la calidad 0 es la más alta.
pub fn Sound_saveAsMP3File_VBR(dx: f64, z: &[&[f64]], inverseQuality: f64) -> R<Vec<u8>> {
    if !(0.0..10.0).contains(&inverseQuality) { return throw("The quality should be in the interval [0, 10).") }
    let mut encoderSettings = prepara(dx, z)?;
    lame_set_VBR_quality(&mut encoderSettings, inverseQuality as f32);
    if lame_set_VBR(&mut encoderSettings, vbr_mode::vbr_mtrh) != 0 { return throw("Error setting bit rate mode.") }
    codifica(encoderSettings, z)
}
