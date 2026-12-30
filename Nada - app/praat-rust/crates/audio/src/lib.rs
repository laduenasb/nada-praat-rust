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
//! Praat 7.0.04, melder/melder_audiofiles.cpp (FLAC).
pub mod flac;
use praat_melder::{throw, Context, MelderError, R};

pub struct Audio {
    pub info: flac::StreamInfo,
    pub channels: Vec<Vec<f64>>,
}

pub fn check_flac_file(data: &[u8]) -> R<flac::StreamDecoder<'_>> {
    let d = flac::StreamDecoder::new(data).map_err(|_|MelderError("Invalid FLAC file".into()))?;
    if d.info.rate == 0 { return throw("FLAC file cannot have a sampling frequency of 0 Hz.") }
    Ok(d)
}
/// Melder_readFlacFile y Melder_DecodeFlac_convert. Igual que Sound_create, inicializa a cero.
pub fn read_flac_file(data: &[u8], mut warning: impl FnMut(String)) -> R<Audio> {
    let d = check_flac_file(data)?;
    let info = d.info;
    let n = info.samples as usize;
    if n == 0 { return throw("Audio file contains 0 samples.") }
    if n*info.channels>1<<27 { return throw("FLAC file too large for in-memory decoding.") }
    let mut channels = vec![vec![0.;n];info.channels];
    let mut pos = 0;
    d.process_until_end_of_stream(MelderError("Error decoding FLAC file.".into()), |h, x| {
        if !matches!(h.bps, 8|16|24|32) || x.len()<info.channels || pos+h.block>n { return throw("Error decoding FLAC file.") }
        let multiplier = 1.0/((1u64<<(h.bps-1))as f64);
        for (output, input) in channels.iter_mut().zip(x) {
            for (o, &v) in output[pos..pos+h.block].iter_mut().zip(input) { *o = v as f64*multiplier }
        }
        pos += h.block;
        Ok(())
    }, |e| {
        if matches!(e, flac::Error::Rewind | flac::Error::RewindSeek) {
            warning(e.status().into())
        } else {
            warning(format!("FLAC decoder error: FLAC__STREAM_DECODER_ERROR_STATUS_{}", e.status()))
        }
    }).context(|| "Audio samples not read from file.".into())?;
    Ok(Audio { info, channels })
}

/// MelderFile_writeAudioFileHeader, rama FLAC.
pub fn flac_encoder(channels: usize, rate: u32, bps: usize) -> R<flac::StreamEncoder> {
    let result = if channels > 8 {
        throw("FLAC files cannot have more than 8 channels.")
    } else {
        flac::StreamEncoder::new(channels, rate, bps)
            .ok_or_else(|| MelderError("Error creating FLAC stream encoder".into()))
    };
    result.context(|| "FLAC header not written.".into())
        .context(|| "16-bit audio file header not written.".into())
}

/// MelderFile_writeFloatToAudio. Praat escala a 16 bits también en archivos de 24 y 32.
pub fn write_float_flac(channels: &[&[f64]], rate: u32, bps: usize) -> R<(Vec<u8>, usize)> {
    let mut encoder = flac_encoder(channels.len(), rate, bps)?;
    let mut clipped = 0;
    let mut samples = [0; 8];
    let n = channels[0].len();
    let error = "Error encoding FLAC stream.\nSamples not written to audio file.";
    if channels.iter().any(|ch| ch.len() != n) { return throw(error); }
    for i in 0..n {
        for (dst,ch) in samples.iter_mut().zip(channels) {
            let v = (ch[i]*32768.0).round();
            if v < -32768.0 || v > 32767.0 { clipped += 1; }
            *dst = v.clamp(-32768.0, 32767.0) as i32;
        }
        if !encoder.process_interleaved(&samples[..channels.len()]) { return throw(error); }
    }
    let bytes = encoder.finish().ok_or_else(|| MelderError(error.into()))?;
    Ok((bytes, clipped))
}

pub mod mp3;

/// MelderFile_checkSoundFile (rama MPEG) y Melder_checkMp3File.
pub fn check_mp3_file(data: &[u8]) -> R<mp3::Mp3File> {
    if data.len() < 16 || !mp3::recognize(data) { return throw("Not an audio file."); }
    mp3::Mp3File::analyze(data).ok_or_else(|| MelderError("Cannot analyze MP3 file".into()))
}

/// Melder_readMp3File y Melder_DecodeMp3_convert.
pub fn read_mp3_file(data: &[u8]) -> R<(mp3::Mp3File, Vec<Vec<f64>>)> {
    let info = check_mp3_file(data)?;
    if info.samples()*info.channels > 1<<27 { return throw("MP3 file too long."); }
    let mut out = vec![vec![0.0; info.samples()];info.channels];
    let mut pos = [0;2];
    let result = info.read(data,0,info.samples(),|ch,pcm| {
        for &v in pcm {
            out[ch][pos[ch]] = (v as f32 / 268435456.0f32) as f64;
            pos[ch] += 1;
        }
    });
    if result.is_none() { return throw("Error decoding MP3 file.\nAudio samples not read from file."); }
    Ok((info,out))
}

pub mod vorbis;

// dwtools/Sound_extensions.cpp, David Weenink y Paul Boersma, GPL-3.0-or-later.
pub fn read_vorbis_file(data:&[u8],warn:impl FnMut(&str))->R<(vorbis::Info,Vec<Vec<f64>>)> {
    let Some(info)=vorbis::analyze(data) else {return throw("Input does not appear to be an Ogg Vorbis bitstream.")};
    if info.samples>(1<<27)/info.channels {return throw("Vorbis file too long.")}
    let mut out=vec![vec![0.;info.samples];info.channels];
    let mut pos=0;
    vorbis::synthesize(data,|i,idx|{
        if i.channels!=info.channels{return Err(format!("The number of channels in all chains should be equal. It changed from {} to {} in chain {}.",info.channels,i.channels,idx))}
        if i.rate!=info.rate{return Err(format!("The sampling frequency in all chains should be equal. It changed from {} to {} in chain {}.",info.rate,i.rate,idx))}
        Ok(())
    },|block|{
        let end=pos+block[0].len();
        if end>info.samples{return Err("The number of samples read is too large.".into())}
        for (dst,src) in out.iter_mut().zip(block){
            for (a,&b) in dst[pos..end].iter_mut().zip(src){*a=b as f64;}
        }
        pos=end;
        Ok(())
    },warn).map_err(MelderError)?;
    Ok((info,out))
}

pub mod opusfile;

// dwtools/praat_David_init.cpp, oggFileRecognizer, David Weenink y Paul Boersma.
#[derive(Debug,PartialEq)]
pub enum OggCodec {Opus,Vorbis}

pub fn recognize_ogg(data:&[u8])->Option<OggCodec>{
    if data.len()<27||!data.starts_with(b"OggS")||data[4]!=0||data[5]!=2{return None}
    Some(if data[6..14]==[0;8]&&data.get(28..36)==Some(b"OpusHead"){
        OggCodec::Opus
    }else{OggCodec::Vorbis})
}

// dwtools/Sound_extensions.cpp, Sound_readFromOggOpusFile.
fn opus_error(error:opusfile::Error)->MelderError {
    use opusfile::Error::*;
    MelderError(match error {
        NotFormat=>"Link doea not have any logical Opus streams.",
        Header=>"Malformed header.",
        Version=>"Unrecognised version number.",
        Unimplemented=>"Feature is not implemented.",
        Timestamp=>"invalid time stamp.",
        BadLink=>"Failed to find data.",
        BadPacket=>"Decoding error.",
        Pending=>"Pendiente de traducir el modo de este cuadro Opus.",
    }.into())
}
pub fn check_opus_file(data:&[u8])->R<opusfile::OpusFile>{
    let file=opusfile::OpusFile::open(data).map_err(opus_error)?;
    let first=&file.links[0].head;
    let rate=if first.input_sample_rate==0 {44100}else{first.input_sample_rate};
    let mut chain=0;
    for link in &file.links {
        if link.samples==0 {continue}
        chain+=1;
        let h=&link.head;
        if h.channels!=first.channels {
            return Err(MelderError(format!("The number of channels in all chains should be equal. It changed from {} to {} in chain {}.",first.channels,h.channels,chain)))
        }
        if h.input_sample_rate!=rate {
            return Err(MelderError(format!("The sampling frequency in all chains should be equal. It changed from {} to {} in chain {}.",rate,h.input_sample_rate,chain)))
        }
    }
    Ok(file)
}

/// Sound_readFromOggOpusFile hasta la llamada a Sound_resample.
pub fn read_opus_48000(data:&[u8])->R<(opusfile::OpusFile,Vec<Vec<f64>>)> {
    let file=check_opus_file(data)?;
    let channels=file.links[0].head.channels;
    if file.samples>(1<<27)/channels{return throw("Opus file too long.")}
    let mut pcm=vec![vec![0.;file.samples];channels];
    let mut i=0;
    file.read_float(data,|_,block|{
        for frame in block.chunks_exact(channels){
            for c in 0..channels {pcm[c][i]=frame[c] as f64;}
            i+=1;
        }
    }).map_err(opus_error)?;
    Ok((file,pcm))
}

mod polyphone;
pub use polyphone::read_polyphone_file;

pub mod lame;
pub mod mp3_guarda;
