// SPDX-License-Identifier: GPL-3.0-or-later
use praat_audio::flac::{Error, Metadata, StreamDecoder, StreamEncoder};

#[test]
fn format_boundaries() {
    use praat_audio::flac::{sample_rate_is_valid, sample_rate_is_subset, blocksize_is_subset};
    assert!(sample_rate_is_valid(1_048_575));
    assert!(!sample_rate_is_valid(1_048_576));
    for rate in [0, 65535, 65536, 65540, 655350, 655360] {
        let ok = matches!(rate, 0 | 65535 | 65540 | 655350);
        assert_eq!(sample_rate_is_subset(rate), ok);
        assert_eq!(StreamEncoder::new(1, rate, 16).is_some(), ok && rate != 0);
    }
    assert!(blocksize_is_subset(4608, 48000));
    assert!(!blocksize_is_subset(4609, 48000));
    assert!(blocksize_is_subset(16384, 48001));
    assert!(!blocksize_is_subset(16385, 48001));
}

#[test]
fn seekpoints_keep_placeholders_and_compact_duplicates() {
    use praat_audio::flac::{seektable_is_legal, seektable_sort, SeekPoint};
    let point = |sample_number| SeekPoint { sample_number, stream_offset: 78, frame_samples: 16 };
    let mut points = [u64::MAX, 4096, 0, 4096, u64::MAX, 1 << 50].map(point);
    assert!(!seektable_is_legal(&points));
    assert!(!seektable_is_legal(&[point(0), point(0)]));
    assert_eq!(seektable_sort(&mut points), 5);
    assert!(seektable_is_legal(&points));
    assert_eq!(points[..5], [0, 4096, 1 << 50, u64::MAX, u64::MAX].map(point));
    assert_eq!(points[5], SeekPoint { sample_number: u64::MAX, stream_offset: 0, frame_samples: 0 });
    assert_eq!(seektable_sort(&mut []), 0);
    assert!(seektable_is_legal(&[]));
}

fn encode(bits: usize, channels: usize) -> Vec<u8> {
    let mut encoder = StreamEncoder::new(channels, 44100, bits).unwrap();
    let samples: Vec<_> = (0..4103 * channels).map(|i| i as i32 % 229 - 117).collect();
    assert!(encoder.process_interleaved(&samples));
    encoder.finish().unwrap()
}

#[test]
fn complete_pcm_checksum() {
    for bits in [8, 12, 16, 20, 24, 32] {
        for channels in [1, 2, 3] {
            let mut bytes = encode(bits, channels);
            for expected in [Some(true), Some(false), None] {
                let decoder = StreamDecoder::new(&bytes).unwrap();
                let mut samples = 0;
                let checked = decoder.process_with_md5((), |header, _| {
                    samples += header.block;
                    Ok(())
                }, |e| panic!("{e:?}")).unwrap();
                assert_eq!(samples, 4103);
                assert_eq!(checked, expected, "{bits} bits, {channels} channels");
                if expected == Some(true) { bytes[26] ^= 1; } else { bytes[26..42].fill(0); }
            }
        }
    }
}

fn block(bytes: &mut Vec<u8>, kind: u8, data: &[u8]) {
    bytes.push(kind);
    bytes.extend_from_slice(&(data.len() as u32).to_be_bytes()[1..]);
    bytes.extend_from_slice(data);
}

#[test]
fn read_blocks_and_resume_at_first_frame() {
    let original = encode(16, 2);
    let mut bytes = original[..42].to_vec();
    block(&mut bytes, 1, &[0; 12]);
    block(&mut bytes, 2, b"testXYZ");
    let mut table = vec![0; 18];
    table[15] = 91;
    table[16] = 16;
    table.extend([255; 18]);
    block(&mut bytes, 3, &table);
    block(&mut bytes, 4, b"\x01\0\0\0v\x01\0\0\0\x03\0\0\0A=B");
    let mut picture = Vec::new();
    for n in [23u32, 0, 0, 1, 2, 24, 0, 1] { picture.extend(n.to_be_bytes()); }
    picture.push(42);
    block(&mut bytes, 6, &picture);
    bytes.extend_from_slice(&original[42..]);
    let decoder = StreamDecoder::new(&bytes).unwrap();
    let mut seen = Vec::new();
    let offset = decoder.read_metadata(|last, item| {
        seen.push(last);
        match item {
            Metadata::StreamInfo(info) => assert_eq!(info.samples, 4103),
            Metadata::Padding(12) | Metadata::Application([b't', b'e', b's', b't'], b"XYZ") => (),
            Metadata::SeekTable(points) => {
                assert_eq!(points[0].stream_offset, 91);
                assert_eq!(points[0].frame_samples, 4096);
                assert_eq!(points[1].sample_number, u64::MAX);
            }
            Metadata::VorbisComment { vendor, entries } if !last => {
                assert_eq!(vendor, b"v");
                assert_eq!(entries, [b"A=B"]);
            }
            Metadata::VorbisComment { entries, .. } if last => assert!(entries.is_empty()),
            Metadata::Picture { kind: 0, width: 1, height: 2, depth: 24, data: [42], .. } => (),
            _ => panic!("{item:?}"),
        }
    }).unwrap();
    assert_eq!(seen, [false, false, false, false, false, false, true]);
    assert_eq!(decoder.index()[0], (0, offset));
    assert_eq!(decoder.process_with_md5((), |_, _| Ok(()), |_| unreachable!()), Ok(Some(true)));
}

#[test]
fn bad_lengths_do_not_cross_block_boundaries() {
    assert!(matches!(StreamDecoder::new(b"fLaC\x01\xff\xff\xff"), Err(Error::Eof)));
    let original = encode(16, 1);
    for (kind, data) in [(2, &b"ab"[..]), (3, &[0; 17]), (4, b"\0\0\0\0\xff\xff\xff\xff"),
                         (4, b"\0\0\0\0\x01\0\0\0\x02\0\0\0a"), (4, &[0; 9]),
                         (4, &[0; 7]), (5, &[0; 396]), (6, &[0; 31])] {
        let mut bytes = original[..42].to_vec();
        block(&mut bytes, kind, data);
        bytes.extend_from_slice(&original[42..]);
        let decoder = StreamDecoder::new(&bytes).unwrap();
        assert_eq!(decoder.read_metadata(|_, _| {}), Err(Error::BadMetadata));
    }
}

#[test]
fn empty_seektable_is_skipped_and_later_info_is_decoded() {
    let original = encode(16, 1);
    let mut bytes = original[..42].to_vec();
    block(&mut bytes, 3, &[]);
    block(&mut bytes, 128, &encode(24, 2)[8..42]);
    let mut seen = vec![];
    StreamDecoder::new(&bytes).unwrap().read_metadata(|last, item| {
        let Metadata::StreamInfo(info) = item else { panic!("unexpected block") };
        seen.push((last, info.bps, info.channels));
    }).unwrap();
    assert_eq!(seen, [(false, 16, 1), (true, 24, 2)]);
}

#[test]
fn cuesheet_tracks_indices_and_truncation() {
    let mut cue = vec![0; 396];
    cue[135] = 98;
    cue[136] = 128;
    cue[395] = 2;
    let mut track = [0; 36];
    track[8] = 1;
    track[21] = 64;
    track[35] = 1;
    cue.extend(track);
    cue.extend([0,0,0,0,0,0,2,76,1,0,0,0]);
    track[8] = 170;
    track[35] = 0;
    cue.extend(track);
    let original = encode(16, 1);
    for n in [396, 431, 443, 479, 480] {
        let mut bytes = original[..42].to_vec();
        block(&mut bytes, 128 + 5, &cue[..n]);
        let decoder = StreamDecoder::new(&bytes).unwrap();
        let mut seen = false;
        let result = decoder.read_metadata(|_, item| {
            if let Metadata::CueSheet { lead_in, is_cd, tracks, .. } = item {
                seen = true;
                assert!(is_cd);
                assert_eq!(lead_in, 98);
                assert!(tracks[0].pre_emphasis);
                assert_eq!(tracks[0].indices, [(588, 1)]);
                assert_eq!(tracks[1].number, 170);
            }
        });
        assert_eq!(seen, n == 480);
        assert_eq!(result, if seen { Ok(bytes.len()) } else { Err(Error::BadMetadata) });
    }
}
