// SPDX-License-Identifier: GPL-3.0-or-later
//! Tipos, constantes y tablas de las cabeceras de external/espeak de Praat 7.0.04, con generar/espeak.py. No editar a mano.
use super::apoyo::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILE_ { pub nada: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct stat { pub st_mode: i32, pub st_size: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct structFileInMemory { pub datos: *mut u8, pub tamano: i64, pub posicion: i64, pub eof: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct structFileInMemorySet { pub size: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct case_conversion_entry { pub codepoint: u32, pub uppercase: u32, pub lowercase: u32, pub titlecase: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub union Campo_id { pub number: i32, pub name: *mut i8, pub string: [i8; 8] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct espeak_EVENT { pub type_: i32, pub unique_identifier: u32, pub text_position: i32, pub length: i32, pub audio_position: i32, pub sample: i32, pub user_data: *mut u8, pub id: Campo_id }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct espeak_VOICE { pub name: *mut i8, pub languages: *mut i8, pub identifier: *mut i8, pub gender: u8, pub age: u8, pub variant: u8, pub xx1: u8, pub score: i32, pub spare: *mut u8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct espeak_ng_OUTPUT_HOOKS { pub outputPhoSymbol: Option<unsafe fn(*mut i8, i32)>, pub outputSilence: Option<unsafe fn(i16)>, pub outputVoiced: Option<unsafe fn(i16)>, pub outputUnvoiced: Option<unsafe fn(i16)> }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WORD_TAB { pub flags: u32, pub start: u16, pub pre_pause: u8, pub sourceix: u16, pub length: u8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ALPHABET { pub name: *mut i8, pub offset: i32, pub range_min: u16, pub range_max: u16, pub language: i32, pub flags: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LANGUAGE_OPTIONS { pub word_gap: i32, pub vowel_pause: i32, pub stress_rule: i32, pub stress_flags: i32, pub unstressed_wd1: i32, pub unstressed_wd2: i32, pub param: [i32; 18], pub length_mods: *mut u8, pub length_mods0: *mut u8, pub numbers: i32, pub numbers2: i32, pub break_numbers: u32, pub max_roman: i32, pub min_roman: i32, pub thousands_sep: i32, pub decimal_sep: i32, pub max_digits: i32, pub ordinal_indicator: *mut i8, pub roman_suffix: *mut u8, pub accents: i32, pub tone_language: i32, pub intonation_group: i32, pub tunes: [u8; 6], pub long_stop: i32, pub max_initial_consonants: i8, pub spelling_stress: bool, pub tone_numbers: i8, pub ideographs: i8, pub textmode: bool, pub dotless_i: i8, pub listx: i32, pub replace_chars: *mut u8, pub our_alphabet: i32, pub alt_alphabet: i32, pub alt_alphabet_lang: i32, pub max_lengthmod: i32, pub lengthen_tonic: i32, pub suffix_add_e: i32, pub lowercase_sentence: bool }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Translator { pub langopts: LANGUAGE_OPTIONS, pub translator_name: i32, pub transpose_max: i32, pub transpose_min: i32, pub transpose_map: *mut i8, pub dictionary_name: [i8; 40], pub phonemes_repeat: [i8; 20], pub phonemes_repeat_count: i32, pub phoneme_tab_ix: i32, pub stress_amps: [u8; 8], pub stress_lengths: [i16; 8], pub dict_condition: i32, pub dict_min_size: i32, pub encoding: i32, pub char_plus_apostrophe: *mut u16, pub punct_within_word: *mut u16, pub chars_ignore: *mut u16, pub letter_bits: [u8; 256], pub letter_bits_offset: i32, pub letter_groups: [*mut u16; 8], pub punct_to_tone: [[u8; 6]; 8], pub data_dictrules: *mut i8, pub data_dictlist: *mut i8, pub dict_hashtab: [*mut i8; 1024], pub letterGroups: [*mut i8; 95], pub groups1: [*mut i8; 256], pub groups3: [*mut i8; 128], pub groups2: [*mut i8; 120], pub groups2_name: [u32; 120], pub n_groups2: i32, pub groups2_count: [u8; 256], pub groups2_start: [u8; 256], pub frequent_pairs: *mut i16, pub expect_verb: i32, pub expect_past: i32, pub expect_verb_s: i32, pub expect_noun: i32, pub prev_last_stress: i32, pub clause_end: *mut i8, pub word_vowel_count: i32, pub word_stressed_count: i32, pub clause_upper_count: i32, pub clause_lower_count: i32, pub prepause_timeout: i32, pub end_stressed_vowel: i32, pub prev_dict_flags: [i32; 2], pub clause_terminator: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PHONEME_TAB { pub mnemonic: u32, pub phflags: u32, pub program: u16, pub code: u8, pub type_: u8, pub start_type: u8, pub end_type: u8, pub std_length: u8, pub length_mod: u8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PHONEME_TAB_LIST { pub name: [i8; 32], pub phoneme_tab_ptr: *mut PHONEME_TAB, pub n_phonemes: i32, pub includes: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct REPLACE_PHONEMES { pub old_ph: u8, pub new_ph: u8, pub type_: i8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PHONEME_PROG_LOG { pub addr: u32, pub length: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct frame_t { pub frflags: i16, pub ffreq: [i16; 7], pub length: u8, pub rms: u8, pub fheight: [u8; 8], pub fwidth: [u8; 6], pub fright: [u8; 3], pub bw: [u8; 4], pub klattp: [u8; 5], pub klattp2: [u8; 5], pub klatt_ap: [u8; 7], pub klatt_bp: [u8; 7], pub spare: u8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct frame_t2 { pub frflags: i16, pub ffreq: [i16; 7], pub length: u8, pub rms: u8, pub fheight: [u8; 8], pub fwidth: [u8; 6], pub fright: [u8; 3], pub bw: [u8; 4], pub klattp: [u8; 5] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WGEN_DATA { pub pitch_env: *mut u8, pub pitch: i32, pub pitch_ix: i32, pub pitch_inc: i32, pub pitch_base: i32, pub pitch_range: i32, pub mix_wavefile: *mut u8, pub n_mix_wavefile: i32, pub mix_wave_scale: i32, pub mix_wave_amp: i32, pub mix_wavefile_ix: i32, pub mix_wavefile_max: i32, pub mix_wavefile_offset: i32, pub amplitude: i32, pub amplitude_v: i32, pub amplitude_fmt: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RESONATOR { pub a: f64, pub b: f64, pub c: f64, pub x1: f64, pub x2: f64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SPECT_SEQ { pub length_total: i16, pub n_frames: u8, pub sqflags: u8, pub frame: [frame_t2; 25] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SPECT_SEQK { pub length_total: i16, pub n_frames: u8, pub sqflags: u8, pub frame: [frame_t; 25] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct frameref_t { pub length: i16, pub frflags: i16, pub frame: *mut frame_t }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PHONEME_LIST2 { pub synthflags: u16, pub phcode: u8, pub stresslevel: u8, pub sourceix: u16, pub wordstress: u8, pub tone_ph: u8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PHONEME_LIST { pub synthflags: u16, pub phcode: u8, pub stresslevel: u8, pub sourceix: u16, pub wordstress: u8, pub tone_ph: u8, pub ph: *mut PHONEME_TAB, pub length: u32, pub env: u8, pub type_: u8, pub prepause: u8, pub amp: u8, pub newword: u8, pub pitch1: u8, pub pitch2: u8, pub std_length: u8, pub phontab_addr: u32, pub sound_param: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PHONEME_DATA { pub pd_control: i32, pub pd_param: [i32; 16], pub sound_addr: [i32; 5], pub sound_param: [i32; 5], pub vowel_transition: [i32; 4], pub pitch_env: i32, pub amp_env: i32, pub ipa_string: [i8; 18] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FMT_PARAMS { pub fmt_control: i32, pub use_vowelin: i32, pub fmt_addr: i32, pub fmt_length: i32, pub fmt_amp: i32, pub fmt2_addr: i32, pub fmt2_lenadj: i32, pub wav_addr: i32, pub wav_amp: i32, pub transition0: i32, pub transition1: i32, pub std_length: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WORD_PH_DATA { pub prev_vowel: PHONEME_LIST }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SPEED_FACTORS { pub pause_factor: i32, pub clause_pause_factor: i32, pub min_pause: u32, pub wav_factor: i32, pub lenmod_factor: i32, pub lenmod2_factor: i32, pub min_sample_len: i32, pub fast_settings: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TUNE { pub name: [i8; 12], pub flags: [u8; 4], pub head_extend: [i8; 8], pub prehead_start: u8, pub prehead_end: u8, pub stressed_env: u8, pub stressed_drop: u8, pub secondary_drop: u8, pub unstressed_shape: u8, pub onset: u8, pub head_start: u8, pub head_end: u8, pub head_last: u8, pub head_max_steps: u8, pub n_head_extend: u8, pub unstr_start: [i8; 3], pub unstr_end: [i8; 3], pub nucleus0_env: u8, pub nucleus0_max: u8, pub nucleus0_min: u8, pub nucleus1_env: u8, pub nucleus1_max: u8, pub nucleus1_min: u8, pub tail_start: u8, pub tail_end: u8, pub split_nucleus_env: u8, pub split_nucleus_max: u8, pub split_nucleus_min: u8, pub split_tail_start: u8, pub split_tail_end: u8, pub split_tune: u8, pub spare: [u8; 8], pub spare2: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct espeak_ng_ERROR_CONTEXT_ { pub type_: i32, pub name: *mut i8, pub version: i32, pub expected_version: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MNEM_TAB { pub mnem: *mut i8, pub value: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RGROUP { pub name: [i8; 13], pub start: *mut u8, pub length: u64, pub group3_ix: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileContext { pub f_log: *mut FILE_, pub word_phonemes: [i8; 200], pub linenum: i32, pub error_count: i32, pub text_mode: bool, pub debug_flag: i32, pub error_need_dictionary: i32, pub hash_chains: [*mut i8; 1024], pub letterGroupsDefined: [i8; 95], pub rule_cond: [i8; 80], pub rule_pre: [i8; 80], pub rule_post: [i8; 80], pub rule_match: [i8; 80], pub rule_phonemes: [i8; 80], pub group_name: [i8; 13], pub group3_ix: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PARAM_STACK { pub type_: i32, pub parameter: [i32; 15] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchRecord { pub points: i32, pub phonemes: *mut i8, pub end_type: i32, pub del_fwd: *mut i8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct espeak_ng_TEXT_DECODER_ { pub current: *mut u8, pub end: *mut u8, pub get: Option<unsafe fn(*mut espeak_ng_TEXT_DECODER_) -> u32>, pub codepage: *mut u16 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct encoding_t { pub get: Option<unsafe fn(*mut espeak_ng_TEXT_DECODER_) -> u32>, pub codepage: *mut u16 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SYLLABLE { pub stress: i8, pub env: i8, pub flags: i8, pub nextph_type: i8, pub pitch1: u8, pub pitch2: u8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TONE_HEAD { pub pre_start: u8, pub pre_end: u8, pub body_start: u8, pub body_end: u8, pub body_drops: *mut i32, pub body_max_steps: u8, pub body_lower_u: i8, pub n_overflow: u8, pub overflow: *mut i8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TONE_NUCLEUS { pub pitch_env0: u8, pub tonic_max0: u8, pub tonic_min0: u8, pub pitch_env1: u8, pub tonic_max1: u8, pub tonic_min1: u8, pub backwards: *mut i16, pub tail_start: u8, pub tail_end: u8, pub flags: u8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct voice_t { pub v_name: [i8; 40], pub language_name: [i8; 20], pub phoneme_tab_ix: i32, pub pitch_base: i32, pub pitch_range: i32, pub speedf1: i32, pub speedf2: i32, pub speedf3: i32, pub speed_percent: i32, pub flutter: i32, pub roughness: i32, pub echo_delay: i32, pub echo_amp: i32, pub n_harmonic_peaks: i32, pub peak_shape: i32, pub voicing: i32, pub formant_factor: i32, pub consonant_amp: i32, pub consonant_ampv: i32, pub samplerate: i32, pub klattv: [i32; 8], pub freq: [i16; 9], pub height: [i16; 9], pub width: [i16; 9], pub freqadd: [i16; 9], pub freq2: [i16; 9], pub height2: [i16; 9], pub breath: [i32; 9], pub breathw: [i32; 9], pub tone_adjust: [u8; 1000] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct resonator_t { pub a: f64, pub b: f64, pub c: f64, pub p1: f64, pub p2: f64, pub a_inc: f64, pub b_inc: f64, pub c_inc: f64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct klatt_global_t { pub synthesis_model: i32, pub outsl: i32, pub samrate: i32, pub FLPhz: i32, pub BLPhz: i32, pub glsource: i32, pub f0_flutter: i32, pub nspfr: i32, pub nper: i32, pub ns: i32, pub T0: i32, pub nopen: i32, pub nmod: i32, pub nrand: i32, pub pulse_shape_a: f64, pub pulse_shape_b: f64, pub minus_pi_t: f64, pub two_pi_t: f64, pub onemd: f64, pub decay: f64, pub amp_bypas: f64, pub amp_voice: f64, pub par_amp_voice: f64, pub amp_aspir: f64, pub amp_frica: f64, pub amp_breth: f64, pub amp_gain0: f64, pub num_samples: i32, pub sample_factor: f64, pub natural_samples: *mut i16, pub original_f0: i32, pub fadein: i32, pub fadeout: i32, pub scale_wav: i32, pub rsn: [resonator_t; 20], pub rsn_next: [resonator_t; 20] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct klatt_frame_t { pub F0hz10: i32, pub AVdb: i32, pub Fhz: [i32; 10], pub Bhz: [i32; 10], pub Ap: [i32; 10], pub Bphz: [i32; 10], pub ASP: i32, pub Kopen: i32, pub Aturb: i32, pub TLTdb: i32, pub AF: i32, pub Kskew: i32, pub AB: i32, pub AVpdb: i32, pub Gain0: i32, pub AVdb_tmp: i32, pub Fhz_next: [i32; 10], pub Bhz_next: [i32; 10] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct klatt_peaks_t { pub freq: i32, pub bw: i32, pub ap: i32, pub bp: i32, pub freq1: f64, pub bw1: f64, pub ap1: f64, pub bp1: f64, pub freq_inc: f64, pub bw_inc: f64, pub ap_inc: f64, pub bp_inc: f64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SOUND_ICON { pub name: i32, pub length: i32, pub data: *mut i8, pub filename: *mut i8 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ACCENTS { pub name: *mut i8, pub accent_flags: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SSML_STACK { pub tag_type: i32, pub voice_variant_number: i32, pub voice_gender: i32, pub voice_age: i32, pub voice_name: [i8; 40], pub language: [i8; 20] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct wavegen_peaks_t { pub freq: i32, pub height: i32, pub left: i32, pub right: i32, pub freq1: f64, pub height1: f64, pub left1: f64, pub right1: f64, pub freq_inc: f64, pub height_inc: f64, pub left_inc: f64, pub right_inc: f64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MBROLA_TAB { pub name: i32, pub next_phoneme: u32, pub mbr_name: i32, pub mbr_name2: i32, pub percent: i32, pub control: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct timespec { pub nada: i32 }
pub const UCD_CATEGORY_GROUP_C: i32 = 0;
pub const UCD_CATEGORY_GROUP_I: i32 = 1;
pub const UCD_CATEGORY_GROUP_L: i32 = 2;
pub const UCD_CATEGORY_GROUP_M: i32 = 3;
pub const UCD_CATEGORY_GROUP_N: i32 = 4;
pub const UCD_CATEGORY_GROUP_P: i32 = 5;
pub const UCD_CATEGORY_GROUP_S: i32 = 6;
pub const UCD_CATEGORY_GROUP_Z: i32 = 7;
pub const UCD_CATEGORY_Cc: i32 = 0;
pub const UCD_CATEGORY_Cf: i32 = 1;
pub const UCD_CATEGORY_Cn: i32 = 2;
pub const UCD_CATEGORY_Co: i32 = 3;
pub const UCD_CATEGORY_Cs: i32 = 4;
pub const UCD_CATEGORY_Ii: i32 = 5;
pub const UCD_CATEGORY_Ll: i32 = 6;
pub const UCD_CATEGORY_Lm: i32 = 7;
pub const UCD_CATEGORY_Lo: i32 = 8;
pub const UCD_CATEGORY_Lt: i32 = 9;
pub const UCD_CATEGORY_Lu: i32 = 10;
pub const UCD_CATEGORY_Mc: i32 = 11;
pub const UCD_CATEGORY_Me: i32 = 12;
pub const UCD_CATEGORY_Mn: i32 = 13;
pub const UCD_CATEGORY_Nd: i32 = 14;
pub const UCD_CATEGORY_Nl: i32 = 15;
pub const UCD_CATEGORY_No: i32 = 16;
pub const UCD_CATEGORY_Pc: i32 = 17;
pub const UCD_CATEGORY_Pd: i32 = 18;
pub const UCD_CATEGORY_Pe: i32 = 19;
pub const UCD_CATEGORY_Pf: i32 = 20;
pub const UCD_CATEGORY_Pi: i32 = 21;
pub const UCD_CATEGORY_Po: i32 = 22;
pub const UCD_CATEGORY_Ps: i32 = 23;
pub const UCD_CATEGORY_Sc: i32 = 24;
pub const UCD_CATEGORY_Sk: i32 = 25;
pub const UCD_CATEGORY_Sm: i32 = 26;
pub const UCD_CATEGORY_So: i32 = 27;
pub const UCD_CATEGORY_Zl: i32 = 28;
pub const UCD_CATEGORY_Zp: i32 = 29;
pub const UCD_CATEGORY_Zs: i32 = 30;
pub const UCD_SCRIPT_Adlm: i32 = 0;
pub const UCD_SCRIPT_Afak: i32 = 1;
pub const UCD_SCRIPT_Aghb: i32 = 2;
pub const UCD_SCRIPT_Ahom: i32 = 3;
pub const UCD_SCRIPT_Arab: i32 = 4;
pub const UCD_SCRIPT_Armi: i32 = 5;
pub const UCD_SCRIPT_Armn: i32 = 6;
pub const UCD_SCRIPT_Avst: i32 = 7;
pub const UCD_SCRIPT_Bali: i32 = 8;
pub const UCD_SCRIPT_Bamu: i32 = 9;
pub const UCD_SCRIPT_Bass: i32 = 10;
pub const UCD_SCRIPT_Batk: i32 = 11;
pub const UCD_SCRIPT_Beng: i32 = 12;
pub const UCD_SCRIPT_Bhks: i32 = 13;
pub const UCD_SCRIPT_Blis: i32 = 14;
pub const UCD_SCRIPT_Bopo: i32 = 15;
pub const UCD_SCRIPT_Brah: i32 = 16;
pub const UCD_SCRIPT_Brai: i32 = 17;
pub const UCD_SCRIPT_Bugi: i32 = 18;
pub const UCD_SCRIPT_Buhd: i32 = 19;
pub const UCD_SCRIPT_Cakm: i32 = 20;
pub const UCD_SCRIPT_Cans: i32 = 21;
pub const UCD_SCRIPT_Cari: i32 = 22;
pub const UCD_SCRIPT_Cham: i32 = 23;
pub const UCD_SCRIPT_Cher: i32 = 24;
pub const UCD_SCRIPT_Cirt: i32 = 25;
pub const UCD_SCRIPT_Copt: i32 = 26;
pub const UCD_SCRIPT_Cprt: i32 = 27;
pub const UCD_SCRIPT_Cyrl: i32 = 28;
pub const UCD_SCRIPT_Cyrs: i32 = 29;
pub const UCD_SCRIPT_Deva: i32 = 30;
pub const UCD_SCRIPT_Dogr: i32 = 31;
pub const UCD_SCRIPT_Dsrt: i32 = 32;
pub const UCD_SCRIPT_Dupl: i32 = 33;
pub const UCD_SCRIPT_Egyd: i32 = 34;
pub const UCD_SCRIPT_Egyh: i32 = 35;
pub const UCD_SCRIPT_Egyp: i32 = 36;
pub const UCD_SCRIPT_Elba: i32 = 37;
pub const UCD_SCRIPT_Ethi: i32 = 38;
pub const UCD_SCRIPT_Geok: i32 = 39;
pub const UCD_SCRIPT_Geor: i32 = 40;
pub const UCD_SCRIPT_Glag: i32 = 41;
pub const UCD_SCRIPT_Gong: i32 = 42;
pub const UCD_SCRIPT_Gonm: i32 = 43;
pub const UCD_SCRIPT_Goth: i32 = 44;
pub const UCD_SCRIPT_Gran: i32 = 45;
pub const UCD_SCRIPT_Grek: i32 = 46;
pub const UCD_SCRIPT_Gujr: i32 = 47;
pub const UCD_SCRIPT_Guru: i32 = 48;
pub const UCD_SCRIPT_Hang: i32 = 49;
pub const UCD_SCRIPT_Hani: i32 = 50;
pub const UCD_SCRIPT_Hano: i32 = 51;
pub const UCD_SCRIPT_Hans: i32 = 52;
pub const UCD_SCRIPT_Hant: i32 = 53;
pub const UCD_SCRIPT_Hatr: i32 = 54;
pub const UCD_SCRIPT_Hebr: i32 = 55;
pub const UCD_SCRIPT_Hira: i32 = 56;
pub const UCD_SCRIPT_Hluw: i32 = 57;
pub const UCD_SCRIPT_Hmng: i32 = 58;
pub const UCD_SCRIPT_Hrkt: i32 = 59;
pub const UCD_SCRIPT_Hung: i32 = 60;
pub const UCD_SCRIPT_Inds: i32 = 61;
pub const UCD_SCRIPT_Ital: i32 = 62;
pub const UCD_SCRIPT_Java: i32 = 63;
pub const UCD_SCRIPT_Jpan: i32 = 64;
pub const UCD_SCRIPT_Jurc: i32 = 65;
pub const UCD_SCRIPT_Kali: i32 = 66;
pub const UCD_SCRIPT_Kana: i32 = 67;
pub const UCD_SCRIPT_Khar: i32 = 68;
pub const UCD_SCRIPT_Khmr: i32 = 69;
pub const UCD_SCRIPT_Khoj: i32 = 70;
pub const UCD_SCRIPT_Knda: i32 = 71;
pub const UCD_SCRIPT_Kore: i32 = 72;
pub const UCD_SCRIPT_Kpel: i32 = 73;
pub const UCD_SCRIPT_Kthi: i32 = 74;
pub const UCD_SCRIPT_Lana: i32 = 75;
pub const UCD_SCRIPT_Laoo: i32 = 76;
pub const UCD_SCRIPT_Latf: i32 = 77;
pub const UCD_SCRIPT_Latg: i32 = 78;
pub const UCD_SCRIPT_Latn: i32 = 79;
pub const UCD_SCRIPT_Lepc: i32 = 80;
pub const UCD_SCRIPT_Limb: i32 = 81;
pub const UCD_SCRIPT_Lina: i32 = 82;
pub const UCD_SCRIPT_Linb: i32 = 83;
pub const UCD_SCRIPT_Lisu: i32 = 84;
pub const UCD_SCRIPT_Loma: i32 = 85;
pub const UCD_SCRIPT_Lyci: i32 = 86;
pub const UCD_SCRIPT_Lydi: i32 = 87;
pub const UCD_SCRIPT_Mahj: i32 = 88;
pub const UCD_SCRIPT_Maka: i32 = 89;
pub const UCD_SCRIPT_Mand: i32 = 90;
pub const UCD_SCRIPT_Mani: i32 = 91;
pub const UCD_SCRIPT_Marc: i32 = 92;
pub const UCD_SCRIPT_Maya: i32 = 93;
pub const UCD_SCRIPT_Medf: i32 = 94;
pub const UCD_SCRIPT_Mend: i32 = 95;
pub const UCD_SCRIPT_Merc: i32 = 96;
pub const UCD_SCRIPT_Mero: i32 = 97;
pub const UCD_SCRIPT_Mlym: i32 = 98;
pub const UCD_SCRIPT_Modi: i32 = 99;
pub const UCD_SCRIPT_Mong: i32 = 100;
pub const UCD_SCRIPT_Moon: i32 = 101;
pub const UCD_SCRIPT_Mroo: i32 = 102;
pub const UCD_SCRIPT_Mtei: i32 = 103;
pub const UCD_SCRIPT_Mult: i32 = 104;
pub const UCD_SCRIPT_Mymr: i32 = 105;
pub const UCD_SCRIPT_Narb: i32 = 106;
pub const UCD_SCRIPT_Nbat: i32 = 107;
pub const UCD_SCRIPT_Newa: i32 = 108;
pub const UCD_SCRIPT_Nkgb: i32 = 109;
pub const UCD_SCRIPT_Nkoo: i32 = 110;
pub const UCD_SCRIPT_Nshu: i32 = 111;
pub const UCD_SCRIPT_Ogam: i32 = 112;
pub const UCD_SCRIPT_Olck: i32 = 113;
pub const UCD_SCRIPT_Orkh: i32 = 114;
pub const UCD_SCRIPT_Orya: i32 = 115;
pub const UCD_SCRIPT_Osge: i32 = 116;
pub const UCD_SCRIPT_Osma: i32 = 117;
pub const UCD_SCRIPT_Palm: i32 = 118;
pub const UCD_SCRIPT_Pauc: i32 = 119;
pub const UCD_SCRIPT_Perm: i32 = 120;
pub const UCD_SCRIPT_Phag: i32 = 121;
pub const UCD_SCRIPT_Phli: i32 = 122;
pub const UCD_SCRIPT_Phlp: i32 = 123;
pub const UCD_SCRIPT_Phlv: i32 = 124;
pub const UCD_SCRIPT_Phnx: i32 = 125;
pub const UCD_SCRIPT_Plrd: i32 = 126;
pub const UCD_SCRIPT_Prti: i32 = 127;
pub const UCD_SCRIPT_Qaak: i32 = 128;
pub const UCD_SCRIPT_Rjng: i32 = 129;
pub const UCD_SCRIPT_Rohg: i32 = 130;
pub const UCD_SCRIPT_Roro: i32 = 131;
pub const UCD_SCRIPT_Runr: i32 = 132;
pub const UCD_SCRIPT_Samr: i32 = 133;
pub const UCD_SCRIPT_Sara: i32 = 134;
pub const UCD_SCRIPT_Sarb: i32 = 135;
pub const UCD_SCRIPT_Saur: i32 = 136;
pub const UCD_SCRIPT_Sgnw: i32 = 137;
pub const UCD_SCRIPT_Shaw: i32 = 138;
pub const UCD_SCRIPT_Shrd: i32 = 139;
pub const UCD_SCRIPT_Sidd: i32 = 140;
pub const UCD_SCRIPT_Sind: i32 = 141;
pub const UCD_SCRIPT_Sinh: i32 = 142;
pub const UCD_SCRIPT_Sogd: i32 = 143;
pub const UCD_SCRIPT_Sogo: i32 = 144;
pub const UCD_SCRIPT_Sora: i32 = 145;
pub const UCD_SCRIPT_Soyo: i32 = 146;
pub const UCD_SCRIPT_Sund: i32 = 147;
pub const UCD_SCRIPT_Sylo: i32 = 148;
pub const UCD_SCRIPT_Syrc: i32 = 149;
pub const UCD_SCRIPT_Syre: i32 = 150;
pub const UCD_SCRIPT_Syrj: i32 = 151;
pub const UCD_SCRIPT_Syrn: i32 = 152;
pub const UCD_SCRIPT_Tagb: i32 = 153;
pub const UCD_SCRIPT_Takr: i32 = 154;
pub const UCD_SCRIPT_Tale: i32 = 155;
pub const UCD_SCRIPT_Talu: i32 = 156;
pub const UCD_SCRIPT_Taml: i32 = 157;
pub const UCD_SCRIPT_Tang: i32 = 158;
pub const UCD_SCRIPT_Tavt: i32 = 159;
pub const UCD_SCRIPT_Telu: i32 = 160;
pub const UCD_SCRIPT_Teng: i32 = 161;
pub const UCD_SCRIPT_Tfng: i32 = 162;
pub const UCD_SCRIPT_Tglg: i32 = 163;
pub const UCD_SCRIPT_Thaa: i32 = 164;
pub const UCD_SCRIPT_Thai: i32 = 165;
pub const UCD_SCRIPT_Tibt: i32 = 166;
pub const UCD_SCRIPT_Tirh: i32 = 167;
pub const UCD_SCRIPT_Ugar: i32 = 168;
pub const UCD_SCRIPT_Vaii: i32 = 169;
pub const UCD_SCRIPT_Visp: i32 = 170;
pub const UCD_SCRIPT_Wara: i32 = 171;
pub const UCD_SCRIPT_Wole: i32 = 172;
pub const UCD_SCRIPT_Xpeo: i32 = 173;
pub const UCD_SCRIPT_Xsux: i32 = 174;
pub const UCD_SCRIPT_Yiii: i32 = 175;
pub const UCD_SCRIPT_Zanb: i32 = 176;
pub const UCD_SCRIPT_Zinh: i32 = 177;
pub const UCD_SCRIPT_Zmth: i32 = 178;
pub const UCD_SCRIPT_Zsym: i32 = 179;
pub const UCD_SCRIPT_Zxxx: i32 = 180;
pub const UCD_SCRIPT_Zyyy: i32 = 181;
pub const UCD_SCRIPT_Zzzz: i32 = 182;
pub const N_LOPTS: i32 = 18;
pub const INTONATION_TYPES: i32 = 8;
pub const PUNCT_INTONATIONS: i32 = 6;
pub const N_HASH_DICT: i32 = 1024;
pub const N_LETTER_GROUPS: i32 = 95;
pub const N_RULE_GROUP2: i32 = 120;
pub const N_MARKER_LENGTH: i32 = 50;
pub const N_PUNCTLIST: i32 = 60;
pub const EISDIR: i32 = 21;
pub const espeakEVENT_LIST_TERMINATED: i32 = 0;
pub const espeakEVENT_WORD: i32 = 1;
pub const espeakEVENT_SENTENCE: i32 = 2;
pub const espeakEVENT_MARK: i32 = 3;
pub const espeakEVENT_PLAY: i32 = 4;
pub const espeakEVENT_END: i32 = 5;
pub const espeakEVENT_MSG_TERMINATED: i32 = 6;
pub const espeakEVENT_PHONEME: i32 = 7;
pub const espeakEVENT_SAMPLERATE: i32 = 8;
pub const POS_CHARACTER: i32 = 1;
pub const POS_WORD: i32 = 2;
pub const POS_SENTENCE: i32 = 3;
pub const AUDIO_OUTPUT_PLAYBACK: i32 = 0;
pub const AUDIO_OUTPUT_RETRIEVAL: i32 = 1;
pub const AUDIO_OUTPUT_SYNCHRONOUS: i32 = 2;
pub const AUDIO_OUTPUT_SYNCH_PLAYBACK: i32 = 3;
pub const EE_OK: i32 = 0;
pub const EE_INTERNAL_ERROR: i32 = (-1);
pub const EE_BUFFER_FULL: i32 = 1;
pub const EE_NOT_FOUND: i32 = 2;
pub const espeakSILENCE: i32 = 0;
pub const espeakRATE: i32 = 1;
pub const espeakVOLUME: i32 = 2;
pub const espeakPITCH: i32 = 3;
pub const espeakRANGE: i32 = 4;
pub const espeakPUNCTUATION: i32 = 5;
pub const espeakCAPITALS: i32 = 6;
pub const espeakWORDGAP: i32 = 7;
pub const espeakOPTIONS: i32 = 8;
pub const espeakINTONATION: i32 = 9;
pub const espeakSSML_BREAK_MUL: i32 = 10;
pub const espeakRESERVED2: i32 = 11;
pub const espeakEMPHASIS: i32 = 12;
pub const espeakLINELENGTH: i32 = 13;
pub const espeakVOICETYPE: i32 = 14;
pub const N_SPEECH_PARAM: i32 = 15;
pub const espeakPUNCT_NONE: i32 = 0;
pub const espeakPUNCT_ALL: i32 = 1;
pub const espeakPUNCT_SOME: i32 = 2;
pub const ENS_GROUP_MASK: i32 = 1879048192;
pub const ENS_GROUP_ERRNO: i32 = 0;
pub const ENS_GROUP_ESPEAK_NG: i32 = 268435456;
pub const ENS_OK: i32 = 0;
pub const ENS_COMPILE_ERROR: i32 = 268435967;
pub const ENS_VERSION_MISMATCH: i32 = 268436223;
pub const ENS_FIFO_BUFFER_FULL: i32 = 268436479;
pub const ENS_NOT_INITIALIZED: i32 = 268436735;
pub const ENS_AUDIO_ERROR: i32 = 268436991;
pub const ENS_VOICE_NOT_FOUND: i32 = 268437247;
pub const ENS_MBROLA_NOT_FOUND: i32 = 268437503;
pub const ENS_MBROLA_VOICE_NOT_FOUND: i32 = 268437759;
pub const ENS_EVENT_BUFFER_FULL: i32 = 268438015;
pub const ENS_NOT_SUPPORTED: i32 = 268438271;
pub const ENS_UNSUPPORTED_PHON_FORMAT: i32 = 268438527;
pub const ENS_NO_SPECT_FRAMES: i32 = 268438783;
pub const ENS_EMPTY_PHONEME_MANIFEST: i32 = 268439039;
pub const ENS_SPEECH_STOPPED: i32 = 268439295;
pub const ENS_UNKNOWN_PHONEME_FEATURE: i32 = 268439551;
pub const ENS_UNKNOWN_TEXT_ENCODING: i32 = 268439807;
pub const ENOUTPUT_MODE_SYNCHRONOUS: i32 = 1;
pub const ENOUTPUT_MODE_SPEAK_AUDIO: i32 = 2;
pub const ENGENDER_UNKNOWN: i32 = 0;
pub const ENGENDER_MALE: i32 = 1;
pub const ENGENDER_FEMALE: i32 = 2;
pub const ENGENDER_NEUTRAL: i32 = 3;
pub const ESPEAKNG_ENCODING_UNKNOWN: i32 = 0;
pub const ESPEAKNG_ENCODING_US_ASCII: i32 = 1;
pub const ESPEAKNG_ENCODING_ISO_8859_1: i32 = 2;
pub const ESPEAKNG_ENCODING_ISO_8859_2: i32 = 3;
pub const ESPEAKNG_ENCODING_ISO_8859_3: i32 = 4;
pub const ESPEAKNG_ENCODING_ISO_8859_4: i32 = 5;
pub const ESPEAKNG_ENCODING_ISO_8859_5: i32 = 6;
pub const ESPEAKNG_ENCODING_ISO_8859_6: i32 = 7;
pub const ESPEAKNG_ENCODING_ISO_8859_7: i32 = 8;
pub const ESPEAKNG_ENCODING_ISO_8859_8: i32 = 9;
pub const ESPEAKNG_ENCODING_ISO_8859_9: i32 = 10;
pub const ESPEAKNG_ENCODING_ISO_8859_10: i32 = 11;
pub const ESPEAKNG_ENCODING_ISO_8859_11: i32 = 12;
pub const ESPEAKNG_ENCODING_ISO_8859_13: i32 = 13;
pub const ESPEAKNG_ENCODING_ISO_8859_14: i32 = 14;
pub const ESPEAKNG_ENCODING_ISO_8859_15: i32 = 15;
pub const ESPEAKNG_ENCODING_ISO_8859_16: i32 = 16;
pub const ESPEAKNG_ENCODING_KOI8_R: i32 = 17;
pub const ESPEAKNG_ENCODING_ISCII: i32 = 18;
pub const ESPEAKNG_ENCODING_UTF_8: i32 = 19;
pub const ESPEAKNG_ENCODING_ISO_10646_UCS_2: i32 = 20;
pub const N_PHONEME_TAB: i32 = 256;
pub const N_PHONEME_TAB_NAME: i32 = 32;
pub const N_REPLACE_PHONEMES: i32 = 60;
pub const N_PHONEME_TABS: i32 = 150;
pub const N_EMBEDDED_VALUES: i32 = 15;
pub const N_SEQ_FRAMES: i32 = 25;
pub const N_PHONEME_DATA_PARAM: i32 = 16;
pub const N_PHONEME_LIST: i32 = 1000;
pub const N_WCMDQ: i32 = 170;
pub const N_ECHO_BUF: i32 = 5500;
pub const N_ENVELOPE_DATA: i32 = 20;
pub const N_PATH_HOME_DEF: i32 = 230;
pub const N_PATH_HOME: i32 = 230;
pub const DOLLAR_UNPR: i32 = 0x01;
pub const DOLLAR_NOPREFIX: i32 = 0x02;
pub const DOLLAR_LIST: i32 = 0x03;
pub const N_WORD_PHONEMES: i32 = 200;
pub const RULE_LINENUM: i32 = 9;
pub const RULE_PHONEMES: i32 = 3;
pub const RULE_PRE_ATSTART: i32 = 8;
pub const RULE_PRE: i32 = 1;
pub const RULE_POST: i32 = 2;
pub const RULE_PH_COMMON: i32 = 4;
pub const RULE_CONDITION: i32 = 5;
pub const RULE_DOLLAR: i32 = 28;
pub const FLAG_UNPRON_TEST: u32 = 0x80000000;
pub const RULE_ENDING: i32 = 14;
pub const SUFX_P: i32 = 0x0400;
pub const RULE_LETTERGP: i32 = 17;
pub const RULE_LETTERGP2: i32 = 18;
pub const RULE_LAST_RULE: i32 = 31;
pub const RULE_SPACE: i32 = 32;
pub const BITNUM_FLAG_TEXTMODE: i32 = 29;
pub const BITNUM_FLAG_HYPHENATED: i32 = 0x2c;
pub const N_WORD_BYTES: i32 = 160;
pub const phonSWITCH: i32 = 21;
pub const BITNUM_FLAG_ONLY_S: i32 = 0x2f;
pub const BITNUM_FLAG_ALLCAPS: i32 = 0x2a;
pub const LETTERGP_A: i32 = 0;
pub const LETTERGP_B: i32 = 1;
pub const LETTERGP_C: i32 = 2;
pub const LETTERGP_F: i32 = 4;
pub const LETTERGP_G: i32 = 5;
pub const LETTERGP_H: i32 = 3;
pub const LETTERGP_Y: i32 = 6;
pub const RULE_DIGIT: i32 = 15;
pub const RULE_NOTVOWEL: i32 = 25;
pub const RULE_NO_SUFFIX: i32 = 24;
pub const RULE_IFVERB: i32 = 26;
pub const RULE_NONALPHA: i32 = 16;
pub const RULE_INC_SCORE: i32 = 12;
pub const RULE_DEC_SCORE: i32 = 60;
pub const RULE_SYLLABLE: i32 = 21;
pub const RULE_STRESSED: i32 = 10;
pub const RULE_DOUBLE: i32 = 11;
pub const RULE_DEL_FWD: i32 = 13;
pub const RULE_CAPITAL: i32 = 19;
pub const RULE_SPELLING: i32 = 31;
pub const RULE_NOVOWELS: i32 = 29;
pub const RULE_SKIPCHARS: i32 = 23;
pub const SUFX_E: i32 = 0x0100;
pub const SUFX_I: i32 = 0x0200;
pub const SUFX_V: i32 = 0x0800;
pub const SUFX_D: i32 = 0x1000;
pub const SUFX_F: i32 = 0x2000;
pub const SUFX_Q: i32 = 0x4000;
pub const SUFX_T: i32 = 0x10000;
pub const SUFX_B: i32 = 0x20000;
pub const SUFX_A: i32 = 0x40000;
pub const SUFX_M: i32 = 0x80000;
pub const RULE_GROUP_START: i32 = 6;
pub const RULE_GROUP_END: i32 = 7;
pub const RULE_REPLACEMENTS: i32 = 20;
pub const PATHSEP: i8 = (b'/' as i8);
pub const SEEK_SET: i32 = 0;
pub const inv: i32 = 0;
pub const nas: i32 = 7233907;
pub const stp: i32 = 7566448;
pub const afr: i32 = 6383218;
pub const frc: i32 = 6713955;
pub const flp: i32 = 6712432;
pub const trl: i32 = 7631468;
pub const apr: i32 = 6385778;
pub const clk: i32 = 6515819;
pub const ejc: i32 = 6646371;
pub const imp: i32 = 6909296;
pub const vwl: i32 = 7763820;
pub const lat: i32 = 7102836;
pub const sib: i32 = 7563618;
pub const blb: i32 = 6450274;
pub const lbd: i32 = 7103076;
pub const bld: i32 = 6450276;
pub const dnt: i32 = 6581876;
pub const alv: i32 = 6384758;
pub const pla: i32 = 7367777;
pub const rfx: i32 = 7497336;
pub const alp: i32 = 6384752;
pub const pal: i32 = 7364972;
pub const vel: i32 = 7759212;
pub const lbv: i32 = 7103094;
pub const uvl: i32 = 7698028;
pub const phr: i32 = 7366770;
pub const glt: i32 = 6777972;
pub const vcd: i32 = 7758692;
pub const vls: i32 = 7761011;
pub const hgh: i32 = 6842216;
pub const smh: i32 = 7564648;
pub const umd: i32 = 7695716;
pub const mid: i32 = 7170404;
pub const lmd: i32 = 7105892;
pub const sml: i32 = 7564652;
pub const low: i32 = 7106423;
pub const fnt: i32 = 6712948;
pub const cnt: i32 = 6516340;
pub const bck: i32 = 6447979;
pub const unr: i32 = 7695986;
pub const rnd: i32 = 7499364;
pub const lgl: i32 = 7104364;
pub const idt: i32 = 6906996;
pub const apc: i32 = 6385763;
pub const lmn: i32 = 7105902;
pub const egs: i32 = 6645619;
pub const igs: i32 = 6907763;
pub const brv: i32 = 6451830;
pub const slv: i32 = 7564406;
pub const stv: i32 = 7566454;
pub const crv: i32 = 6517366;
pub const glc: i32 = 6777955;
pub const ptr: i32 = 7369842;
pub const cmp: i32 = 6516080;
pub const mrd: i32 = 7172708;
pub const lrd: i32 = 7107172;
pub const syl: i32 = 7567724;
pub const nsy: i32 = 7238521;
pub const asp: i32 = 6386544;
pub const nrs: i32 = 7238259;
pub const lrs: i32 = 7107187;
pub const unx: i32 = 7695992;
pub const pzd: i32 = 7371364;
pub const vzd: i32 = 7764580;
pub const fzd: i32 = 6716004;
pub const nzd: i32 = 7240292;
pub const rzd: i32 = 7502436;
pub const atr: i32 = 6386802;
pub const rtr: i32 = 7500914;
pub const fts: i32 = 6714483;
pub const lns: i32 = 7106163;
pub const est: i32 = 6648692;
pub const hlg: i32 = 6843495;
pub const lng: i32 = 7106151;
pub const elg: i32 = 6646887;
pub const ERROR_CONTEXT_FILE: i32 = 0;
pub const ERROR_CONTEXT_VERSION: i32 = 1;
pub const phINVALID: i32 = 15;
pub const phSTRESS: i32 = 1;
pub const phonEND_WORD: i32 = 15;
pub const phVOWEL: i32 = 2;
pub const espeakPHONEMES_IPA: i32 = 0x02;
pub const espeakPHONEMES_TIE: i32 = 0x80;
pub const PHLIST_START_OF_WORD: i32 = 1;
pub const PHLIST_START_OF_SENTENCE: i32 = 4;
pub const PHLIST_START_OF_CLAUSE: i32 = 8;
pub const SFLAG_SYLLABLE: i32 = 0x04;
pub const STRESS_IS_PRIORITY: i32 = 5;
pub const STRESS_IS_SECONDARY: i32 = 3;
pub const SFLAG_LENGTHEN: i32 = 0x08;
pub const phonLENGTHEN: i32 = 12;
pub const phonSYLLABIC: i32 = 20;
pub const LETTERGP_VOWEL2: i32 = 7;
pub const STRESS_IS_UNSTRESSED: i32 = 1;
pub const phonSTRESS_PREV: i32 = 8;
pub const STRESS_IS_PRIMARY: i32 = 4;
pub const STRESS_IS_DIMINISHED: i32 = 0;
pub const phFLAGBIT_NONSYLLABIC: i32 = 20;
pub const phNONSYLLABIC: u32 = 1048576;
pub const phFLAGBIT_UNSTRESSED: i32 = 1;
pub const phUNSTRESSED: u32 = 2;
pub const S_PRIORITY_STRESS: i32 = 0x20000;
pub const phonSTRESS_D: i32 = 3;
pub const phonSTRESS_U: i32 = 2;
pub const phonSTRESS_2: i32 = 4;
pub const phonSTRESS_3: i32 = 5;
pub const phonSTRESS_P: i32 = 6;
pub const phonSTRESS_P2: i32 = 7;
pub const phonSTRESS_TONIC: i32 = 26;
pub const phonSCHWA: i32 = 13;
pub const phFLAGBIT_LONG: i32 = 21;
pub const phLONG: u32 = 2097152;
pub const STRESSPOSN_2LLH: i32 = 8;
pub const STRESSPOSN_2L: i32 = 1;
pub const STRESSPOSN_2R: i32 = 2;
pub const S_FINAL_SPANISH: i32 = 0x200;
pub const phNASAL: i32 = 8;
pub const S_FINAL_LONG: i32 = 0x80000;
pub const STRESSPOSN_1R: i32 = 3;
pub const STRESSPOSN_3R: i32 = 4;
pub const STRESSPOSN_SYLCOUNT: i32 = 5;
pub const phSTOP: i32 = 4;
pub const STRESSPOSN_1RH: i32 = 6;
pub const STRESSPOSN_1RU: i32 = 7;
pub const STRESSPOSN_ALL: i32 = 9;
pub const STRESSPOSN_GREENLANDIC: i32 = 12;
pub const STRESSPOSN_1SL: i32 = 13;
pub const STRESSPOSN_EU: i32 = 15;
pub const S_FINAL_VOWEL_UNSTRESSED: i32 = 0x100;
pub const S_2_SYL_2: i32 = 0x1000;
pub const S_INITIAL_2: i32 = 0x2000;
pub const S_FINAL_NO_2: i32 = 0x10;
pub const STRESS_IS_NOT_STRESSED: i32 = 2;
pub const S_NO_AUTO_2: i32 = 0x20;
pub const S_2_TO_HEAVY: i32 = 0x40;
pub const S_FIRST_PRIMARY: i32 = 0x80;
pub const phonPAUSE_NOLINK: i32 = 11;
pub const phonPAUSE_VSHORT: i32 = 23;
pub const phPAUSE: i32 = 0;
pub const S_FINAL_DIM: i32 = 0x04;
pub const S_NO_DIM: i32 = 0x02;
pub const S_MID_DIM: i32 = 0x10000;
pub const LOPT_IT_LENGTHEN: i32 = 1;
pub const REPLACED_E: i8 = (b'E' as i8);
pub const FLAG_SUFFIX_VOWEL: i32 = 0x08000000;
pub const SUFX_UNPRON: i32 = 0x8000;
pub const FLAG_PREFIX_REMOVED: i32 = 0x800000;
pub const BITNUM_FLAG_ALT: i32 = 14;
pub const FLAG_HYPHEN_AFTER: i32 = 0x4000;
pub const LOPT_SUFFIX: i32 = 15;
pub const FLAG_SUFFIX_REMOVED: i32 = 0x2000;
pub const FLAG_FIRST_UPPER: i32 = 0x2;
pub const FLAG_HYPHEN: i32 = 0x80;
pub const espeakPHONEMES_TRACE: i32 = 0x08;
pub const FLAG_NO_TRACE: i32 = 0x10000000;
pub const N_PHONEME_BYTES: i32 = 160;
pub const LOPT_BRACKET_PAUSE_ANNOUNCED: i32 = 17;
pub const LOPT_BRACKET_PAUSE: i32 = 12;
pub const LOPT_DIERESES: i32 = 0;
pub const AL_WORDS: i32 = 0x04;
pub const FLAG_SPELLWORD: i32 = 0x1000;
pub const FLAG_DONT_SWITCH_TRANSLATOR: i32 = 0x1000;
pub const FLAG_NO_PREFIX: i32 = 0x20000000;
pub const FLAG_LOOKUP_SYMBOL: i32 = 0x40000000;
pub const FLAG_EMPHASIZED2: i32 = 0xc00;
pub const FLAG_SKIPWORDS: i32 = 0x80;
pub const FLAG_STRESS_END: i32 = 0x200;
pub const FLAG_SUFX: i32 = 0x04;
pub const FLAG_STEM: i32 = 0x10000;
pub const FLAG_ONLY: i32 = 0x4000;
pub const FLAG_ONLY_S: i32 = 0x8000;
pub const FLAG_SUFX_S: i32 = 0x08;
pub const FLAG_CAPITAL: i32 = 0x200;
pub const FLAG_ALLCAPS: i32 = 0x400;
pub const FLAG_ALL_UPPER: i32 = 0x1;
pub const FLAG_NEEDS_DOT: i32 = 0x02000000;
pub const FLAG_HAS_DOT: i32 = 0x10000;
pub const FLAG_ATEND: i32 = 0x20000;
pub const FLAG_ATSTART: i32 = 0x40000;
pub const FLAG_FIRST_WORD: i32 = 0x200;
pub const FLAG_SENTENCE: i32 = 0x2000;
pub const CLAUSE_TYPE_SENTENCE: i32 = 0x00080000;
pub const FLAG_VERB: i32 = 0x10;
pub const FLAG_ALT7_TRANS: i32 = 0x200000;
pub const FLAG_PAST: i32 = 0x40;
pub const FLAG_NOUN: i32 = 0x20;
pub const FLAG_NATIVE: i32 = 0x80000;
pub const FLAG_ALT2_TRANS: i32 = 0x10000;
pub const FLAG_ALT_TRANS: i32 = 0x8000;
pub const FLAG_FOUND_ATTRIBUTES: i32 = 0x40000000;
pub const FLAG_FOUND: u32 = 0x80000000;
pub const FLAG_TEXTMODE: i32 = 0x20000000;
pub const FLAG_MAX3: i32 = 0x08000000;
pub const FLAG_ACCENT: i32 = 0x800;
pub const FLAG_SUFX_E_ADDED: i32 = 0x10;
pub const FLAG_ALLOW_TEXTMODE: i32 = 0x02;
pub const LEADING_2_BITS: i32 = 0xc0;
pub const UTF8_TAIL_BITS: i32 = 0x80;
pub const espeakCHARS_WCHAR: i32 = 3;
pub const espeakCHARS_AUTO: i32 = 0;
pub const espeakCHARS_UTF8: i32 = 1;
pub const espeakCHARS_8BIT: i32 = 2;
pub const espeakCHARS_16BIT: i32 = 4;
pub const ENOMEM: i32 = 12;
pub const OPTION_EMPHASIZE_PENULTIMATE: i32 = 0x200;
pub const phonPAUSE: i32 = 9;
pub const phonDEFAULTTONE: i32 = 17;
pub const phonPAUSE_CLAUSE: i32 = 27;
pub const N_PEAKS: i32 = 9;
pub const N_TONE_ADJUST: i32 = 1000;
pub const LOPT_APOSTROPHE: i32 = 16;
pub const LOPT_PREFIXES: i32 = 2;
pub const LOPT_REGRESSIVE_VOICING: i32 = 3;
pub const LOPT_UNPRONOUNCABLE: i32 = 4;
pub const LOPT_SONORANT_MIN: i32 = 5;
pub const N_VOICES_LIST: i32 = 350;
pub const N_RSN: i32 = 20;
pub const M_PI: f64 = 3.141592653589793;
pub const IMPULSIVE: i32 = 1;
pub const NATURAL: i32 = 2;
pub const SAMPLED: i32 = 3;
pub const SAMPLED2: i32 = 4;
pub const RLP: i32 = 18;
pub const ALL_PARALLEL: i32 = 2;
pub const Rnz: i32 = 0;
pub const Rnpc: i32 = 9;
pub const R8c: i32 = 8;
pub const R7c: i32 = 7;
pub const R6c: i32 = 6;
pub const R5c: i32 = 5;
pub const R4c: i32 = 4;
pub const R3c: i32 = 3;
pub const R2c: i32 = 2;
pub const R1c: i32 = 1;
pub const R1p: i32 = 11;
pub const Rnpp: i32 = 10;
pub const R2p: i32 = 12;
pub const R6p: i32 = 16;
pub const Rout: i32 = 19;
pub const RGL: i32 = 17;
pub const F_NZ: i32 = 0;
pub const Rparallel: i32 = 10;
pub const N_KLATTP: i32 = 10;
pub const KLATT_AV: i32 = 0;
pub const KLATT_AVp: i32 = 6;
pub const KLATT_Fric: i32 = 7;
pub const KLATT_FricBP: i32 = 8;
pub const KLATT_Aspr: i32 = 3;
pub const KLATT_Turb: i32 = 9;
pub const KLATT_Skew: i32 = 4;
pub const KLATT_Tilt: i32 = 2;
pub const KLATT_Kopen: i32 = 5;
pub const STEPSIZE: i32 = 64;
pub const WCMD_KLATT: i32 = 1;
pub const WCMD_WAVE: i32 = 6;
pub const WCMD_PAUSE: i32 = 5;
pub const FRFLAG_KLATT: i32 = 0x01;
pub const KLATT_FNZ: i32 = 1;
pub const F_NP: i32 = 9;
pub const CASCADE_PARALLEL: i32 = 1;
pub const V_NAME: i32 = 1;
pub const V_LANGUAGE: i32 = 2;
pub const V_GENDER: i32 = 3;
pub const V_PHONEMES: i32 = 4;
pub const V_DICTIONARY: i32 = 5;
pub const V_VARIANTS: i32 = 6;
pub const V_MAINTAINER: i32 = 7;
pub const V_STATUS: i32 = 8;
pub const V_FORMANT: i32 = 9;
pub const V_PITCH: i32 = 10;
pub const V_ECHO: i32 = 11;
pub const V_FLUTTER: i32 = 12;
pub const V_ROUGHNESS: i32 = 13;
pub const V_CLARITY: i32 = 14;
pub const V_TONE: i32 = 15;
pub const V_VOICING: i32 = 16;
pub const V_BREATH: i32 = 17;
pub const V_BREATHW: i32 = 18;
pub const V_LOWERCASE_SENTENCE: i32 = 19;
pub const V_WORDGAP: i32 = 20;
pub const V_INTONATION: i32 = 21;
pub const V_TUNES: i32 = 22;
pub const V_SPELLINGSTRESS: i32 = 23;
pub const V_STRESSLENGTH: i32 = 24;
pub const V_STRESSAMP: i32 = 25;
pub const V_STRESSADD: i32 = 26;
pub const V_DICTRULES: i32 = 27;
pub const V_STRESSRULE: i32 = 28;
pub const V_STRESSOPT: i32 = 29;
pub const V_NUMBERS: i32 = 30;
pub const V_MBROLA: i32 = 31;
pub const V_KLATT: i32 = 32;
pub const V_FAST: i32 = 33;
pub const V_SPEED: i32 = 34;
pub const V_DICTMIN: i32 = 35;
pub const V_REPLACE: i32 = 36;
pub const V_CONSONANTS: i32 = 37;
pub const N_SOUNDICON_TAB: i32 = 80;
pub const FLAG_ACCENT_BEFORE: i32 = 0x1000;
pub const NUM_ORDINAL_DOT: i32 = 0x00010000;
pub const FLAG_NOSPACE: i32 = 0x100;
pub const FLAG_COMMA_AFTER: i32 = 0x20000;
pub const FLAG_ALT3_TRANS: i32 = 0x20000;
pub const NUM_ROMAN_CAPITALS: i32 = 0x02000000;
pub const NUM_ROMAN_ORDINAL: i32 = 0x08000000;
pub const NUM_ROMAN_AFTER: i32 = 0x04000000;
pub const FLAG_ORDINAL: i32 = 0x8000;
pub const NUM2_THOUSANDS_VAR_BITS: i32 = 0x000001c0;
pub const NUM2_THOUSANDS_VAR1: i32 = 0x00000040;
pub const NUM2_THOUSANDS_VAR2: i32 = 0x00000080;
pub const NUM2_THOUSANDS_VAR3: i32 = 0x000000c0;
pub const NUM2_THOUSANDS_VAR4: i32 = 0x00000100;
pub const NUM2_THOUSANDS_VAR5: i32 = 0x00000140;
pub const NUM_OMIT_1_THOUSAND: i32 = 0x00200000;
pub const NUM2_ORDINAL_AND_THOUSANDS: i32 = 0x00040000;
pub const NUM2_NO_TEEN_ORDINALS: i32 = 0x00002000;
pub const NUM2_MULTIPLE_ORDINAL: i32 = 0x00001000;
pub const NUM_VIGESIMAL: i32 = 0x00100000;
pub const NUM_SWAP_TENS: i32 = 0x00000010;
pub const NUM_AND_UNITS: i32 = 0x00000020;
pub const NUM2_ORDINAL_NO_AND: i32 = 0x00000800;
pub const NUM_SINGLE_VOWEL: i32 = 0x00000200;
pub const NUM2_ORDINAL_DROP_VOWEL: i32 = 0x00080000;
pub const NUM_SINGLE_STRESS_L: i32 = 0x10000000;
pub const NUM_SINGLE_STRESS: i32 = 0x00000100;
pub const NUM_ZERO_HUNDRED: i32 = 0x00400000;
pub const NUM_1900: i32 = 0x00000800;
pub const NUM2_MYRIADS: i32 = 0x00004000;
pub const NUM2_SWAP_THOUSANDS: i32 = 0x00000200;
pub const NUM_AND_HUNDRED: i32 = 0x00040000;
pub const NUM2_OMIT_1_HUNDRED_ONLY: i32 = 0x00020000;
pub const NUM_OMIT_1_HUNDRED: i32 = 0x00000400;
pub const NUM_HUNDRED_AND: i32 = 0x00000040;
pub const NUM_HUNDRED_AND_DIGIT: i32 = 0x00800000;
pub const NUM_THOUSAND_AND: i32 = 0x00080000;
pub const NUM2_ZERO_TENS: i32 = 0x00100000;
pub const NUM_SINGLE_AND: i32 = 0x00000080;
pub const phonPAUSE_SHORT: i32 = 10;
pub const INT_MAX: i32 = 2147483647;
pub const NUM_ALLOW_SPACE: i32 = 0x00001000;
pub const FLAG_MULTIPLE_SPACES: i32 = 0x40000;
pub const NUM2_PERCENT_BEFORE: i32 = 0x00010000;
pub const NUM_DFRACTION_BITS: i32 = 0x0000e000;
pub const NUM_DFRACTION_4: i32 = 0x00008000;
pub const NUM_DFRACTION_2: i32 = 0x00004000;
pub const NUM_DFRACTION_1: i32 = 0x00002000;
pub const NUM_DFRACTION_5: i32 = 0x0000a000;
pub const NUM_DFRACTION_6: i32 = 0x0000c000;
pub const NUM_DFRACTION_3: i32 = 0x00006000;
pub const NUM_DFRACTION_7: i32 = 0x0000e000;
pub const NUM_NOPAUSE: i32 = 0x00020000;
pub const SAYAS_DIGITS1: i32 = 0xc1;
pub const FLAG_INDIVIDUAL_DIGITS: i32 = 0x80000;
pub const EINVAL: i32 = 22;
pub const phFRICATIVE: i32 = 6;
pub const phVSTOP: i32 = 5;
pub const phFLAGBIT_TRILL: i32 = 7;
pub const phTRILL: u32 = 128;
pub const phFLAGBIT_SIBILANT: i32 = 5;
pub const phSIBILANT: u32 = 32;
pub const phARTICULATION: i32 = 0xf0000;
pub const phPLACE_BILABIAL: i32 = 1;
pub const phPLACE_LABIODENTAL: i32 = 2;
pub const phPLACE_DENTAL: i32 = 3;
pub const phPLACE_ALVEOLAR: i32 = 4;
pub const phPLACE_RETROFLEX: i32 = 5;
pub const phPLACE_PALATO_ALVEOLAR: i32 = 6;
pub const phPLACE_PALATAL: i32 = 7;
pub const phFLAGBIT_PALATAL: i32 = 9;
pub const phPALATAL: u32 = 512;
pub const phPLACE_VELAR: i32 = 8;
pub const phPLACE_LABIO_VELAR: i32 = 9;
pub const phPLACE_UVULAR: i32 = 10;
pub const phPLACE_PHARYNGEAL: i32 = 11;
pub const phPLACE_GLOTTAL: i32 = 12;
pub const phFLAGBIT_VOICED: i32 = 4;
pub const phVOICED: u32 = 16;
pub const phFLAGBIT_VOICELESS: i32 = 3;
pub const phVOICELESS: u32 = 8;
pub const phonPAUSE_LONG: i32 = 24;
pub const phonGLOTTALSTOP: i32 = 19;
pub const SFLAG_SWITCHED_LANG: i32 = 0x20;
pub const SFLAG_PROMOTE_STRESS: i32 = 0x40;
pub const SFLAG_EMBEDDED: i32 = 0x02;
pub const i_REPLACE_NEXT_PHONEME: i32 = 0x02;
pub const pd_CHANGE_NEXTPHONEME: i32 = 2;
pub const i_INSERT_PHONEME: i32 = 0x03;
pub const pd_INSERTPHONEME: i32 = 3;
pub const i_CHANGE_PHONEME: i32 = 0x01;
pub const pd_CHANGEPHONEME: i32 = 1;
pub const phVFRICATIVE: i32 = 7;
pub const phLIQUID: i32 = 3;
pub const i_APPEND_PHONEME: i32 = 0x04;
pub const pd_APPENDPHONEME: i32 = 4;
pub const PITCHfall: i32 = 0;
pub const i_SET_LENGTH: i32 = 0x0a;
pub const phFLAGBIT_PREVOICE: i32 = 25;
pub const phPREVOICE: u32 = 33554432;
pub const PHLIST_END_OF_CLAUSE: i32 = 2;
pub const UCD_PROPERTY_WHITE_SPACE: u64 = 0x0000000000000001;
pub const UCD_PROPERTY_PATTERN_WHITE_SPACE: u64 = 0x0000000040000000;
pub const UCD_PROPERTY_HYPHEN: u64 = 0x0000000000000010;
pub const UCD_PROPERTY_PREPENDED_CONCATENATION_MARK: u64 = 0x0000000100000000;
pub const UCD_PROPERTY_BIDI_CONTROL: u64 = 0x0000000000000002;
pub const UCD_PROPERTY_JOIN_CONTROL: u64 = 0x0000000000000004;
pub const UCD_PROPERTY_OTHER_GRAPHEME_EXTEND: u64 = 0x0000000000020000;
pub const UCD_PROPERTY_EMOJI_COMPONENT: u64 = 0x0000004000000000;
pub const UCD_PROPERTY_OTHER_MATH: u64 = 0x0000000000000080;
pub const UCD_PROPERTY_DEPRECATED: u64 = 0x0000000000800000;
pub const ESPEAKNG_PROPERTY_EXCLAMATION_MARK: u64 = 0x2000000000000000;
pub const ESPEAKNG_PROPERTY_COMMA: u64 = 0x1000000000000000;
pub const ESPEAKNG_PROPERTY_FULL_STOP: u64 = 0x8000000000000000;
pub const ESPEAKNG_PROPERTY_COLON: u64 = 0x0800000000000000;
pub const ESPEAKNG_PROPERTY_SEMI_COLON: u64 = 0x0400000000000000;
pub const ESPEAKNG_PROPERTY_QUESTION_MARK: u64 = 0x4000000000000000;
pub const UCD_PROPERTY_OTHER_DEFAULT_IGNORABLE_CODE_POINT: u64 = 0x0000000000400000;
pub const UCD_PROPERTY_PATTERN_SYNTAX: u64 = 0x0000000080000000;
pub const UCD_PROPERTY_NONCHARACTER_CODE_POINT: u64 = 0x0000000000010000;
pub const UCD_PROPERTY_EXTENDED_PICTOGRAPHIC: u64 = 0x0000008000000000;
pub const UCD_PROPERTY_HEX_DIGIT: u64 = 0x0000000000000100;
pub const UCD_PROPERTY_ASCII_HEX_DIGIT: u64 = 0x0000000000000200;
pub const UCD_PROPERTY_SOFT_DOTTED: u64 = 0x0000000001000000;
pub const UCD_PROPERTY_EMOJI: u64 = 0x0000000200000000;
pub const UCD_PROPERTY_DIACRITIC: u64 = 0x0000000000001000;
pub const UCD_PROPERTY_OTHER_LOWERCASE: u64 = 0x0000000000004000;
pub const UCD_PROPERTY_EXTENDER: u64 = 0x0000000000002000;
pub const UCD_PROPERTY_LOGICAL_ORDER_EXCEPTION: u64 = 0x0000000002000000;
pub const ESPEAKNG_PROPERTY_ELLIPSIS: u64 = 0x0200000000000000;
pub const UCD_PROPERTY_IDEOGRAPHIC: u64 = 0x0000000000000800;
pub const UCD_PROPERTY_UNIFIED_IDEOGRAPH: u64 = 0x0000000000200000;
pub const UCD_PROPERTY_OTHER_ALPHABETIC: u64 = 0x0000000000000400;
pub const UCD_PROPERTY_VARIATION_SELECTOR: u64 = 0x0000000020000000;
pub const UCD_PROPERTY_OTHER_ID_START: u64 = 0x0000000004000000;
pub const UCD_PROPERTY_OTHER_UPPERCASE: u64 = 0x0000000000008000;
pub const UCD_PROPERTY_OTHER_ID_CONTINUE: u64 = 0x0000000008000000;
pub const UCD_PROPERTY_DASH: u64 = 0x0000000000000008;
pub const ESPEAKNG_PROPERTY_EXTENDED_DASH: u64 = 0x0080000000000000;
pub const UCD_PROPERTY_QUOTATION_MARK: u64 = 0x0000000000000020;
pub const UCD_PROPERTY_TERMINAL_PUNCTUATION: u64 = 0x0000000000000040;
pub const UCD_PROPERTY_SENTENCE_TERMINAL: u64 = 0x0000000010000000;
pub const ESPEAKNG_PROPERTY_OPTIONAL_SPACE_AFTER: u64 = 0x0040000000000000;
pub const ESPEAKNG_PROPERTY_INVERTED_TERMINAL_PUNCTUATION: u64 = 0x0010000000000000;
pub const ESPEAKNG_PROPERTY_PUNCTUATION_IN_WORD: u64 = 0x0020000000000000;
pub const ESPEAKNG_PROPERTY_PARAGRAPH_SEPARATOR: u64 = 0x0100000000000000;
pub const UCD_PROPERTY_EMOJI_PRESENTATION: u64 = 0x0000000400000000;
pub const UCD_PROPERTY_EMOJI_MODIFIER: u64 = 0x0000000800000000;
pub const UCD_PROPERTY_EMOJI_MODIFIER_BASE: u64 = 0x0000001000000000;
pub const UCD_PROPERTY_RADICAL: u64 = 0x0000000000100000;
pub const UCD_PROPERTY_IDS_BINARY_OPERATOR: u64 = 0x0000000000040000;
pub const UCD_PROPERTY_IDS_TRINARY_OPERATOR: u64 = 0x0000000000080000;
pub const UCD_PROPERTY_REGIONAL_INDICATOR: u64 = 0x0000002000000000;
pub const N_PARAM_STACK: i32 = 20;
pub const CLAUSE_INTONATION_FULL_STOP: i32 = 0x00000000;
pub const CLAUSE_PERIOD: i32 = 524328;
pub const CLAUSE_OPTIONAL_SPACE_AFTER: i32 = 0x00008000;
pub const CLAUSE_INTONATION_QUESTION: i32 = 0x00002000;
pub const CLAUSE_QUESTION: i32 = 532520;
pub const CLAUSE_PUNCTUATION_IN_WORD: i32 = 0x00100000;
pub const CLAUSE_INTONATION_EXCLAMATION: i32 = 0x00003000;
pub const CLAUSE_EXCLAMATION: i32 = 536621;
pub const CLAUSE_INTONATION_COMMA: i32 = 0x00001000;
pub const CLAUSE_TYPE_CLAUSE: i32 = 0x00040000;
pub const CLAUSE_COMMA: i32 = 266260;
pub const CLAUSE_COLON: i32 = 262174;
pub const CLAUSE_SEMICOLON: i32 = 266270;
pub const CLAUSE_SPEAK_PUNCTUATION_NAME: i32 = 0x00200000;
pub const CLAUSE_PARAGRAPH: i32 = 524358;
pub const CLAUSE_INTONATION_NONE: i32 = 0x00004000;
pub const CLAUSE_TYPE_NONE: i32 = 0x00000000;
pub const CLAUSE_NONE: i32 = 16384;
pub const LOPT_ANNOUNCE_PUNCT: i32 = 13;
pub const EMBED_S: i32 = 2;
pub const CLAUSE_SHORTFALL: i32 = 262148;
pub const CLAUSE_INTONATION_TYPE: i32 = 0x00007000;
pub const CLAUSE_SHORTCOMMA: i32 = 266244;
pub const CLAUSE_TYPE_EOF: i32 = 0x00010000;
pub const CLAUSE_EOF: i32 = 589864;
pub const SAYAS_SINGLE_CHARS: i32 = 0x14;
pub const SAYAS_KEY: i32 = 0x24;
pub const CLAUSE_TYPE_VOICE_CHANGE: i32 = 0x00020000;
pub const CTRL_EMBEDDED: i32 = 0x01;
pub const CLAUSE_VOICE: i32 = 147456;
pub const CHAR_EMPHASIS: i32 = 0x0530;
pub const CLAUSE_DOT_AFTER_LAST_WORD: i32 = 0x00400000;
pub const CHAR_COMMA_BREAK: i32 = 0x0557;
pub const espeakRATE_MAXIMUM: i32 = 450;
pub const EMBED_S2: i32 = 8;
pub const espeakRATE_MINIMUM: i32 = 80;
pub const EMBED_A: i32 = 3;
pub const EMBED_P: i32 = 1;
pub const EMBED_R: i32 = 4;
pub const phFLAGBIT_LENGTHENSTOP: i32 = 22;
pub const phLENGTHENSTOP: u32 = 4194304;
pub const phFLAGBIT_NOPAUSE: i32 = 24;
pub const phNOPAUSE: u32 = 16777216;
pub const phFLAGBIT_BRKAFTER: i32 = 14;
pub const phBRKAFTER: u32 = 16384;
pub const LOPT_MAXAMP_EOC: i32 = 7;
pub const S_NO_EOC_LENGTHEN: i32 = 0x200000;
pub const S_EO_CLAUSE1: i32 = 0x40000;
pub const PITCHrise: i32 = 2;
pub const SFLAG_SEQCONTINUE: i32 = 0x01;
pub const espeakRATE_NORMAL: i32 = 175;
pub const espeakINITIALIZE_PHONEME_EVENTS: i32 = 0x0001;
pub const espeakINITIALIZE_PHONEME_IPA: i32 = 0x0002;
pub const espeakSSML: i32 = 0x10;
pub const espeakPHONEMES: i32 = 0x100;
pub const espeakENDPAUSE: i32 = 0x1000;
pub const EMBED_T: i32 = 6;
pub const SSML_SPEAK: i32 = 1;
pub const SSML_VOICE: i32 = 2;
pub const SSML_PROSODY: i32 = 3;
pub const SSML_SAYAS: i32 = 4;
pub const SSML_MARK: i32 = 5;
pub const SSML_SENTENCE: i32 = 6;
pub const SSML_PARAGRAPH: i32 = 7;
pub const SSML_PHONEME: i32 = 8;
pub const SSML_SUB: i32 = 9;
pub const SSML_STYLE: i32 = 10;
pub const SSML_AUDIO: i32 = 11;
pub const SSML_EMPHASIS: i32 = 12;
pub const SSML_BREAK: i32 = 13;
pub const SSML_IGNORE_TEXT: i32 = 14;
pub const HTML_BREAK: i32 = 15;
pub const HTML_NOSPACE: i32 = 16;
pub const SSML_CLOSE: i32 = 0x20;
pub const SAYAS_CHARS: i32 = 0x12;
pub const SAYAS_DIGITS: i32 = 0x40;
pub const SAYAS_GLYPHS: i32 = 0x13;
pub const CLAUSE_PAUSE_LONG: i32 = 0x00800000;
pub const FRFLAG_VOWEL_CENTRE: i32 = 0x02;
pub const SFLAG_DICTIONARY: i32 = 0x10;
pub const LOPT_REDUCE: i32 = 8;
pub const CONDITION_IS_PHONEME_TYPE: i32 = 0x00;
pub const CONDITION_IS_PLACE_OF_ARTICULATION: i32 = 0x20;
pub const CONDITION_IS_PHFLAG_SET: i32 = 0x40;
pub const CONDITION_IS_OTHER: i32 = 0x80;
pub const isBreak: i32 = 17;
pub const SFLAG_NEXT_PAUSE: i32 = 0x2000;
pub const isWordStart: i32 = 18;
pub const isWordEnd: i32 = 19;
pub const isAfterStress: i32 = 9;
pub const isNotVowel: i32 = 10;
pub const isFinalVowel: i32 = 11;
pub const isVoiced: i32 = 12;
pub const isFirstVowel: i32 = 13;
pub const isSecondVowel: i32 = 14;
pub const isTranslationGiven: i32 = 16;
pub const pd_FORNEXTPH: i32 = 0x2;
pub const phonVOWELTYPES: i32 = 28;
pub const i_IPA_NAME: i32 = 0x0d;
pub const INSTN_CONTINUE: i32 = 0x0002;
pub const i_LENGTH_MOD: i32 = 0x09;
pub const INSTN_RETURN: i32 = 0x0001;
pub const i_APPEND_IFNEXTVOWEL: i32 = 0x05;
pub const i_ADD_LENGTH: i32 = 0x0c;
pub const i_NOT: i32 = 0x0003;
pub const i_JUMP_FALSE: i32 = 0x6800;
pub const pd_ADDWAV: i32 = 4;
pub const pd_VWLSTART: i32 = 2;
pub const pd_VWLEND: i32 = 3;
pub const WCMD_AMPLITUDE: i32 = 8;
pub const WCMD_PHONEME_ALIGNMENT: i32 = 16;
pub const WCMD_PITCH: i32 = 9;
pub const WCMD_FMT_AMPLITUDE: i32 = 14;
pub const pd_DONTLENGTHEN: i32 = 0x4;
pub const WCMD_WAVE2: i32 = 7;
pub const pd_WAV: i32 = 1;
pub const pd_LENGTHMOD: i32 = 10;
pub const FRFLAG_COPIED: i32 = 0x8000;
pub const FRFLAG_LEN_MOD2: i32 = 0x4000;
pub const FRFLAG_FORMANT_RATE: i32 = 0x20;
pub const FRFLAG_BREAK: i32 = 0x10;
pub const WCMD_SPECT2: i32 = 4;
pub const FRFLAG_BREAK_LF: i32 = 0x08;
pub const WCMD_SPECT: i32 = 3;
pub const LOPT_LONG_VOWEL_THRESHOLD: i32 = 14;
pub const WCMD_KLATT2: i32 = 2;
pub const FRFLAG_LEN_MOD: i32 = 0x04;
pub const FRFLAG_DEFER_WAV: i32 = 0x80;
pub const FRFLAG_MODULATE: i32 = 0x40;
pub const WCMD_MARKER: i32 = 10;
pub const WCMD_VOICE: i32 = 11;
pub const EMBED_I: i32 = 7;
pub const EMBED_M: i32 = 10;
pub const EMBED_U: i32 = 11;
pub const WCMD_EMBEDDED: i32 = 12;
pub const MIN_WCMDQ: i32 = 25;
pub const LOPT_WORD_MERGE: i32 = 6;
pub const pd_FMT: i32 = 0;
pub const i_PAUSE_BEFORE: i32 = 0x07;
pub const AL_DONT_NAME: i32 = 0x01;
pub const AL_NOT_LETTERS: i32 = 0x02;
pub const AL_NO_SYMBOL: i32 = 0x10;
pub const AL_NOT_CODE: i32 = 0x08;
pub const NUM_DEFAULT: i32 = 0x00000001;
pub const BREAK_THOUSANDS: i32 = 0x49249248;
pub const STRESSPOSN_1L: i32 = 0;
pub const NUM_ROMAN: i32 = 0x01000000;
pub const NUM_DECIMAL_COMMA: i32 = 0x00000008;
pub const NUM2_THOUSANDPLEX_VAR_THOUSANDS: i32 = 0x00000002;
pub const BREAK_LAKH_BN: i32 = 0x24924aa8;
pub const S_FINAL_DIM_ONLY: i32 = 0x06;
pub const LOPT_COMBINE_WORDS: i32 = 9;
pub const BREAK_LAKH_HI: i32 = 0x00014aa8;
pub const BREAK_LAKH: u32 = 0xaaaaaaa8;
pub const NUM2_ENGLISH_NUMERALS: i32 = 0x00008000;
pub const NUM_THOUS_SPACE: i32 = 0x00000004;
pub const NUM2_THOUSANDPLEX_VAR_MILLIARDS: i32 = 0x00000008;
pub const S_HYPEN_UNSTRESS: i32 = 0x100000;
pub const LOPT_ALT: i32 = 11;
pub const LOPT_CAPS_IN_WORD: i32 = 10;
pub const BREAK_MYRIADS: i32 = 0x11111110;
pub const NUM2_THOUSANDPLEX_VAR_ALL: i32 = 0x0000001e;
pub const BREAK_LAKH_DV: i32 = 0x000014a8;
pub const BREAK_LAKH_UR: i32 = 0x000052a8;
pub const BREAK_INDIVIDUAL: i32 = 0x00000018;
pub const N_TR_SOURCE: i32 = 800;
pub const EMBED_Y: i32 = 9;
pub const EMBED_F: i32 = 13;
pub const EMBED_B: i32 = 12;
pub const FLAG_EMBEDDED: i32 = 0x40;
pub const FLAG_DELETE_WORD: i32 = 0x100000;
pub const FLAG_PHONEMES: i32 = 0x8;
pub const FLAG_COMBINE: i32 = 0x800000;
pub const FLAG_TRANSLATOR2: i32 = 0x400000;
pub const FLAG_PAUSE1: i32 = 0x10000000;
pub const FLAG_PREPAUSE: i32 = 0x100;
pub const FLAG_LAST_WORD: i32 = 0x10;
pub const phonCAPITAL: i32 = 18;
pub const phonX1: i32 = 22;
pub const FLAG_DOUBLING: i32 = 0x4000;
pub const FLAG_STRESS_END2: i32 = 0x400;
pub const FLAG_EMPHASIZED: i32 = 0x800;
pub const FLAG_CHAR_REPLACED: i32 = 0x200000;
pub const N_CLAUSE_WORDS: i32 = 300;
pub const CLAUSE_PAUSE: i32 = 0x00000fff;
pub const FLAG_FOCUS: i32 = 0x400;
pub const FLAG_HAS_PLURAL: i32 = 0x4;
pub const FLAG_ALLOW_DOT: i32 = 0x01000000;
pub const FLAG_WAS_UNPRONOUNCABLE: i32 = 0x04000000;
pub const espeakKEEP_NAMEDATA: i32 = 0x2000;
pub const FLAG_ABBREV: i32 = 0x2000;
pub const FLAG_UPPERS: i32 = 0x3;
pub const OPTION_EMPHASIZE_ALLCAPS: i32 = 0x100;
pub const FLAG_UNSTRESS_END: i32 = 0x800;
pub const FLAG_PASTF: i32 = 0x8;
pub const FLAG_VERBF: i32 = 0x1;
pub const FLAG_VERBSF: i32 = 0x2;
pub const FLAG_NOUNF: i32 = 0x4;
pub const FLAG_VERB_EXT: i32 = 0x100;
pub const EMBED_H: i32 = 5;
pub const ENV_LEN: i32 = 128;
pub const INT32_MAX: i32 = 2147483647;
// sintab.h
pub static mut sin_tab: [i16; 2048] = [0, (-25), (-50), (-75), (-100), (-125), (-150), (-175), (-201), (-226), (-251), (-276), (-301), (-326), (-351), (-376), (-401), (-427), (-452), (-477), (-502), (-527), (-552), (-577), (-602), (-627), (-652), (-677), (-702), (-727), (-752), (-777), (-802), (-827), (-852), (-877), (-902), (-927), (-952), (-977), (-1002), (-1027), (-1052), (-1077), (-1102), (-1127), (-1152), (-1177), (-1201), (-1226), (-1251), (-1276), (-1301), (-1326), (-1350), (-1375), (-1400), (-1425), (-1449), (-1474), (-1499), (-1523), (-1548), (-1573), (-1597), (-1622), (-1647), (-1671), (-1696), (-1721), (-1745), (-1770), (-1794), (-1819), (-1843), (-1868), (-1892), (-1917), (-1941), (-1965), (-1990), (-2014), (-2038), (-2063), (-2087), (-2111), (-2136), (-2160), (-2184), (-2208), (-2233), (-2257), (-2281), (-2305), (-2329), (-2353), (-2377), (-2401), (-2425), (-2449), (-2473), (-2497), (-2521), (-2545), (-2569), (-2593), (-2617), (-2640), (-2664), (-2688), (-2712), (-2735), (-2759), (-2783), (-2806), (-2830), (-2853), (-2877), (-2900), (-2924), (-2947), (-2971), (-2994), (-3018), (-3041), (-3064), (-3088), (-3111), (-3134), (-3157), (-3180), (-3204), (-3227), (-3250), (-3273), (-3296), (-3319), (-3342), (-3365), (-3388), (-3410), (-3433), (-3456), (-3479), (-3502), (-3524), (-3547), (-3570), (-3592), (-3615), (-3637), (-3660), (-3682), (-3705), (-3727), (-3749), (-3772), (-3794), (-3816), (-3839), (-3861), (-3883), (-3905), (-3927), (-3949), (-3971), (-3993), (-4015), (-4037), (-4059), (-4080), (-4102), (-4124), (-4146), (-4167), (-4189), (-4211), (-4232), (-4254), (-4275), (-4296), (-4318), (-4339), (-4360), (-4382), (-4403), (-4424), (-4445), (-4466), (-4487), (-4508), (-4529), (-4550), (-4571), (-4592), (-4613), (-4633), (-4654), (-4675), (-4695), (-4716), (-4736), (-4757), (-4777), (-4798), (-4818), (-4838), (-4859), (-4879), (-4899), (-4919), (-4939), (-4959), (-4979), (-4999), (-5019), (-5039), (-5059), (-5078), (-5098), (-5118), (-5137), (-5157), (-5176), (-5196), (-5215), (-5235), (-5254), (-5273), (-5292), (-5311), (-5331), (-5350), (-5369), (-5388), (-5406), (-5425), (-5444), (-5463), (-5482), (-5500), (-5519), (-5537), (-5556), (-5574), (-5593), (-5611), (-5629), (-5648), (-5666), (-5684), (-5702), (-5720), (-5738), (-5756), (-5774), (-5791), (-5809), (-5827), (-5844), (-5862), (-5880), (-5897), (-5914), (-5932), (-5949), (-5966), (-5984), (-6001), (-6018), (-6035), (-6052), (-6069), (-6085), (-6102), (-6119), (-6136), (-6152), (-6169), (-6185), (-6202), (-6218), (-6235), (-6251), (-6267), (-6283), (-6299), (-6315), (-6331), (-6347), (-6363), (-6379), (-6395), (-6410), (-6426), (-6441), (-6457), (-6472), (-6488), (-6503), (-6518), (-6533), (-6549), (-6564), (-6579), (-6594), (-6608), (-6623), (-6638), (-6653), (-6667), (-6682), (-6696), (-6711), (-6725), (-6739), (-6754), (-6768), (-6782), (-6796), (-6810), (-6824), (-6838), (-6852), (-6865), (-6879), (-6893), (-6906), (-6920), (-6933), (-6946), (-6960), (-6973), (-6986), (-6999), (-7012), (-7025), (-7038), (-7051), (-7064), (-7076), (-7089), (-7101), (-7114), (-7126), (-7139), (-7151), (-7163), (-7175), (-7187), (-7199), (-7211), (-7223), (-7235), (-7247), (-7259), (-7270), (-7282), (-7293), (-7305), (-7316), (-7327), (-7338), (-7349), (-7361), (-7372), (-7382), (-7393), (-7404), (-7415), (-7425), (-7436), (-7446), (-7457), (-7467), (-7478), (-7488), (-7498), (-7508), (-7518), (-7528), (-7538), (-7548), (-7557), (-7567), (-7577), (-7586), (-7596), (-7605), (-7614), (-7623), (-7633), (-7642), (-7651), (-7660), (-7668), (-7677), (-7686), (-7695), (-7703), (-7712), (-7720), (-7728), (-7737), (-7745), (-7753), (-7761), (-7769), (-7777), (-7785), (-7793), (-7800), (-7808), (-7816), (-7823), (-7830), (-7838), (-7845), (-7852), (-7859), (-7866), (-7873), (-7880), (-7887), (-7894), (-7900), (-7907), (-7914), (-7920), (-7926), (-7933), (-7939), (-7945), (-7951), (-7957), (-7963), (-7969), (-7975), (-7980), (-7986), (-7991), (-7997), (-8002), (-8008), (-8013), (-8018), (-8023), (-8028), (-8033), (-8038), (-8043), (-8047), (-8052), (-8057), (-8061), (-8066), (-8070), (-8074), (-8078), (-8082), (-8086), (-8090), (-8094), (-8098), (-8102), (-8105), (-8109), (-8113), (-8116), (-8119), (-8123), (-8126), (-8129), (-8132), (-8135), (-8138), (-8141), (-8143), (-8146), (-8149), (-8151), (-8153), (-8156), (-8158), (-8160), (-8162), (-8164), (-8166), (-8168), (-8170), (-8172), (-8174), (-8175), (-8177), (-8178), (-8179), (-8181), (-8182), (-8183), (-8184), (-8185), (-8186), (-8187), (-8187), (-8188), (-8189), (-8189), (-8190), (-8190), (-8190), (-8190), (-8190), (-8191), (-8190), (-8190), (-8190), (-8190), (-8190), (-8189), (-8189), (-8188), (-8187), (-8187), (-8186), (-8185), (-8184), (-8183), (-8182), (-8181), (-8179), (-8178), (-8177), (-8175), (-8174), (-8172), (-8170), (-8168), (-8166), (-8164), (-8162), (-8160), (-8158), (-8156), (-8153), (-8151), (-8149), (-8146), (-8143), (-8141), (-8138), (-8135), (-8132), (-8129), (-8126), (-8123), (-8119), (-8116), (-8113), (-8109), (-8105), (-8102), (-8098), (-8094), (-8090), (-8086), (-8082), (-8078), (-8074), (-8070), (-8066), (-8061), (-8057), (-8052), (-8047), (-8043), (-8038), (-8033), (-8028), (-8023), (-8018), (-8013), (-8008), (-8002), (-7997), (-7991), (-7986), (-7980), (-7975), (-7969), (-7963), (-7957), (-7951), (-7945), (-7939), (-7933), (-7926), (-7920), (-7914), (-7907), (-7900), (-7894), (-7887), (-7880), (-7873), (-7866), (-7859), (-7852), (-7845), (-7838), (-7830), (-7823), (-7816), (-7808), (-7800), (-7793), (-7785), (-7777), (-7769), (-7761), (-7753), (-7745), (-7737), (-7728), (-7720), (-7712), (-7703), (-7695), (-7686), (-7677), (-7668), (-7660), (-7651), (-7642), (-7633), (-7623), (-7614), (-7605), (-7596), (-7586), (-7577), (-7567), (-7557), (-7548), (-7538), (-7528), (-7518), (-7508), (-7498), (-7488), (-7478), (-7467), (-7457), (-7446), (-7436), (-7425), (-7415), (-7404), (-7393), (-7382), (-7372), (-7361), (-7349), (-7338), (-7327), (-7316), (-7305), (-7293), (-7282), (-7270), (-7259), (-7247), (-7235), (-7223), (-7211), (-7199), (-7187), (-7175), (-7163), (-7151), (-7139), (-7126), (-7114), (-7101), (-7089), (-7076), (-7064), (-7051), (-7038), (-7025), (-7012), (-6999), (-6986), (-6973), (-6960), (-6946), (-6933), (-6920), (-6906), (-6893), (-6879), (-6865), (-6852), (-6838), (-6824), (-6810), (-6796), (-6782), (-6768), (-6754), (-6739), (-6725), (-6711), (-6696), (-6682), (-6667), (-6653), (-6638), (-6623), (-6608), (-6594), (-6579), (-6564), (-6549), (-6533), (-6518), (-6503), (-6488), (-6472), (-6457), (-6441), (-6426), (-6410), (-6395), (-6379), (-6363), (-6347), (-6331), (-6315), (-6299), (-6283), (-6267), (-6251), (-6235), (-6218), (-6202), (-6185), (-6169), (-6152), (-6136), (-6119), (-6102), (-6085), (-6069), (-6052), (-6035), (-6018), (-6001), (-5984), (-5966), (-5949), (-5932), (-5914), (-5897), (-5880), (-5862), (-5844), (-5827), (-5809), (-5791), (-5774), (-5756), (-5738), (-5720), (-5702), (-5684), (-5666), (-5648), (-5629), (-5611), (-5593), (-5574), (-5556), (-5537), (-5519), (-5500), (-5482), (-5463), (-5444), (-5425), (-5406), (-5388), (-5369), (-5350), (-5331), (-5311), (-5292), (-5273), (-5254), (-5235), (-5215), (-5196), (-5176), (-5157), (-5137), (-5118), (-5098), (-5078), (-5059), (-5039), (-5019), (-4999), (-4979), (-4959), (-4939), (-4919), (-4899), (-4879), (-4859), (-4838), (-4818), (-4798), (-4777), (-4757), (-4736), (-4716), (-4695), (-4675), (-4654), (-4633), (-4613), (-4592), (-4571), (-4550), (-4529), (-4508), (-4487), (-4466), (-4445), (-4424), (-4403), (-4382), (-4360), (-4339), (-4318), (-4296), (-4275), (-4254), (-4232), (-4211), (-4189), (-4167), (-4146), (-4124), (-4102), (-4080), (-4059), (-4037), (-4015), (-3993), (-3971), (-3949), (-3927), (-3905), (-3883), (-3861), (-3839), (-3816), (-3794), (-3772), (-3749), (-3727), (-3705), (-3682), (-3660), (-3637), (-3615), (-3592), (-3570), (-3547), (-3524), (-3502), (-3479), (-3456), (-3433), (-3410), (-3388), (-3365), (-3342), (-3319), (-3296), (-3273), (-3250), (-3227), (-3204), (-3180), (-3157), (-3134), (-3111), (-3088), (-3064), (-3041), (-3018), (-2994), (-2971), (-2947), (-2924), (-2900), (-2877), (-2853), (-2830), (-2806), (-2783), (-2759), (-2735), (-2712), (-2688), (-2664), (-2640), (-2617), (-2593), (-2569), (-2545), (-2521), (-2497), (-2473), (-2449), (-2425), (-2401), (-2377), (-2353), (-2329), (-2305), (-2281), (-2257), (-2233), (-2208), (-2184), (-2160), (-2136), (-2111), (-2087), (-2063), (-2038), (-2014), (-1990), (-1965), (-1941), (-1917), (-1892), (-1868), (-1843), (-1819), (-1794), (-1770), (-1745), (-1721), (-1696), (-1671), (-1647), (-1622), (-1597), (-1573), (-1548), (-1523), (-1499), (-1474), (-1449), (-1425), (-1400), (-1375), (-1350), (-1326), (-1301), (-1276), (-1251), (-1226), (-1201), (-1177), (-1152), (-1127), (-1102), (-1077), (-1052), (-1027), (-1002), (-977), (-952), (-927), (-902), (-877), (-852), (-827), (-802), (-777), (-752), (-727), (-702), (-677), (-652), (-627), (-602), (-577), (-552), (-527), (-502), (-477), (-452), (-427), (-401), (-376), (-351), (-326), (-301), (-276), (-251), (-226), (-201), (-175), (-150), (-125), (-100), (-75), (-50), (-25), 0, 25, 50, 75, 100, 125, 150, 175, 201, 226, 251, 276, 301, 326, 351, 376, 401, 427, 452, 477, 502, 527, 552, 577, 602, 627, 652, 677, 702, 727, 752, 777, 802, 827, 852, 877, 902, 927, 952, 977, 1002, 1027, 1052, 1077, 1102, 1127, 1152, 1177, 1201, 1226, 1251, 1276, 1301, 1326, 1350, 1375, 1400, 1425, 1449, 1474, 1499, 1523, 1548, 1573, 1597, 1622, 1647, 1671, 1696, 1721, 1745, 1770, 1794, 1819, 1843, 1868, 1892, 1917, 1941, 1965, 1990, 2014, 2038, 2063, 2087, 2111, 2136, 2160, 2184, 2208, 2233, 2257, 2281, 2305, 2329, 2353, 2377, 2401, 2425, 2449, 2473, 2497, 2521, 2545, 2569, 2593, 2617, 2640, 2664, 2688, 2712, 2735, 2759, 2783, 2806, 2830, 2853, 2877, 2900, 2924, 2947, 2971, 2994, 3018, 3041, 3064, 3088, 3111, 3134, 3157, 3180, 3204, 3227, 3250, 3273, 3296, 3319, 3342, 3365, 3388, 3410, 3433, 3456, 3479, 3502, 3524, 3547, 3570, 3592, 3615, 3637, 3660, 3682, 3705, 3727, 3749, 3772, 3794, 3816, 3839, 3861, 3883, 3905, 3927, 3949, 3971, 3993, 4015, 4037, 4059, 4080, 4102, 4124, 4146, 4167, 4189, 4211, 4232, 4254, 4275, 4296, 4318, 4339, 4360, 4382, 4403, 4424, 4445, 4466, 4487, 4508, 4529, 4550, 4571, 4592, 4613, 4633, 4654, 4675, 4695, 4716, 4736, 4757, 4777, 4798, 4818, 4838, 4859, 4879, 4899, 4919, 4939, 4959, 4979, 4999, 5019, 5039, 5059, 5078, 5098, 5118, 5137, 5157, 5176, 5196, 5215, 5235, 5254, 5273, 5292, 5311, 5331, 5350, 5369, 5388, 5406, 5425, 5444, 5463, 5482, 5500, 5519, 5537, 5556, 5574, 5593, 5611, 5629, 5648, 5666, 5684, 5702, 5720, 5738, 5756, 5774, 5791, 5809, 5827, 5844, 5862, 5880, 5897, 5914, 5932, 5949, 5966, 5984, 6001, 6018, 6035, 6052, 6069, 6085, 6102, 6119, 6136, 6152, 6169, 6185, 6202, 6218, 6235, 6251, 6267, 6283, 6299, 6315, 6331, 6347, 6363, 6379, 6395, 6410, 6426, 6441, 6457, 6472, 6488, 6503, 6518, 6533, 6549, 6564, 6579, 6594, 6608, 6623, 6638, 6653, 6667, 6682, 6696, 6711, 6725, 6739, 6754, 6768, 6782, 6796, 6810, 6824, 6838, 6852, 6865, 6879, 6893, 6906, 6920, 6933, 6946, 6960, 6973, 6986, 6999, 7012, 7025, 7038, 7051, 7064, 7076, 7089, 7101, 7114, 7126, 7139, 7151, 7163, 7175, 7187, 7199, 7211, 7223, 7235, 7247, 7259, 7270, 7282, 7293, 7305, 7316, 7327, 7338, 7349, 7361, 7372, 7382, 7393, 7404, 7415, 7425, 7436, 7446, 7457, 7467, 7478, 7488, 7498, 7508, 7518, 7528, 7538, 7548, 7557, 7567, 7577, 7586, 7596, 7605, 7614, 7623, 7633, 7642, 7651, 7660, 7668, 7677, 7686, 7695, 7703, 7712, 7720, 7728, 7737, 7745, 7753, 7761, 7769, 7777, 7785, 7793, 7800, 7808, 7816, 7823, 7830, 7838, 7845, 7852, 7859, 7866, 7873, 7880, 7887, 7894, 7900, 7907, 7914, 7920, 7926, 7933, 7939, 7945, 7951, 7957, 7963, 7969, 7975, 7980, 7986, 7991, 7997, 8002, 8008, 8013, 8018, 8023, 8028, 8033, 8038, 8043, 8047, 8052, 8057, 8061, 8066, 8070, 8074, 8078, 8082, 8086, 8090, 8094, 8098, 8102, 8105, 8109, 8113, 8116, 8119, 8123, 8126, 8129, 8132, 8135, 8138, 8141, 8143, 8146, 8149, 8151, 8153, 8156, 8158, 8160, 8162, 8164, 8166, 8168, 8170, 8172, 8174, 8175, 8177, 8178, 8179, 8181, 8182, 8183, 8184, 8185, 8186, 8187, 8187, 8188, 8189, 8189, 8190, 8190, 8190, 8190, 8190, 8191, 8190, 8190, 8190, 8190, 8190, 8189, 8189, 8188, 8187, 8187, 8186, 8185, 8184, 8183, 8182, 8181, 8179, 8178, 8177, 8175, 8174, 8172, 8170, 8168, 8166, 8164, 8162, 8160, 8158, 8156, 8153, 8151, 8149, 8146, 8143, 8141, 8138, 8135, 8132, 8129, 8126, 8123, 8119, 8116, 8113, 8109, 8105, 8102, 8098, 8094, 8090, 8086, 8082, 8078, 8074, 8070, 8066, 8061, 8057, 8052, 8047, 8043, 8038, 8033, 8028, 8023, 8018, 8013, 8008, 8002, 7997, 7991, 7986, 7980, 7975, 7969, 7963, 7957, 7951, 7945, 7939, 7933, 7926, 7920, 7914, 7907, 7900, 7894, 7887, 7880, 7873, 7866, 7859, 7852, 7845, 7838, 7830, 7823, 7816, 7808, 7800, 7793, 7785, 7777, 7769, 7761, 7753, 7745, 7737, 7728, 7720, 7712, 7703, 7695, 7686, 7677, 7668, 7660, 7651, 7642, 7633, 7623, 7614, 7605, 7596, 7586, 7577, 7567, 7557, 7548, 7538, 7528, 7518, 7508, 7498, 7488, 7478, 7467, 7457, 7446, 7436, 7425, 7415, 7404, 7393, 7382, 7372, 7361, 7349, 7338, 7327, 7316, 7305, 7293, 7282, 7270, 7259, 7247, 7235, 7223, 7211, 7199, 7187, 7175, 7163, 7151, 7139, 7126, 7114, 7101, 7089, 7076, 7064, 7051, 7038, 7025, 7012, 6999, 6986, 6973, 6960, 6946, 6933, 6920, 6906, 6893, 6879, 6865, 6852, 6838, 6824, 6810, 6796, 6782, 6768, 6754, 6739, 6725, 6711, 6696, 6682, 6667, 6653, 6638, 6623, 6608, 6594, 6579, 6564, 6549, 6533, 6518, 6503, 6488, 6472, 6457, 6441, 6426, 6410, 6395, 6379, 6363, 6347, 6331, 6315, 6299, 6283, 6267, 6251, 6235, 6218, 6202, 6185, 6169, 6152, 6136, 6119, 6102, 6085, 6069, 6052, 6035, 6018, 6001, 5984, 5966, 5949, 5932, 5914, 5897, 5880, 5862, 5844, 5827, 5809, 5791, 5774, 5756, 5738, 5720, 5702, 5684, 5666, 5648, 5629, 5611, 5593, 5574, 5556, 5537, 5519, 5500, 5482, 5463, 5444, 5425, 5406, 5388, 5369, 5350, 5331, 5311, 5292, 5273, 5254, 5235, 5215, 5196, 5176, 5157, 5137, 5118, 5098, 5078, 5059, 5039, 5019, 4999, 4979, 4959, 4939, 4919, 4899, 4879, 4859, 4838, 4818, 4798, 4777, 4757, 4736, 4716, 4695, 4675, 4654, 4633, 4613, 4592, 4571, 4550, 4529, 4508, 4487, 4466, 4445, 4424, 4403, 4382, 4360, 4339, 4318, 4296, 4275, 4254, 4232, 4211, 4189, 4167, 4146, 4124, 4102, 4080, 4059, 4037, 4015, 3993, 3971, 3949, 3927, 3905, 3883, 3861, 3839, 3816, 3794, 3772, 3749, 3727, 3705, 3682, 3660, 3637, 3615, 3592, 3570, 3547, 3524, 3502, 3479, 3456, 3433, 3410, 3388, 3365, 3342, 3319, 3296, 3273, 3250, 3227, 3204, 3180, 3157, 3134, 3111, 3088, 3064, 3041, 3018, 2994, 2971, 2947, 2924, 2900, 2877, 2853, 2830, 2806, 2783, 2759, 2735, 2712, 2688, 2664, 2640, 2617, 2593, 2569, 2545, 2521, 2497, 2473, 2449, 2425, 2401, 2377, 2353, 2329, 2305, 2281, 2257, 2233, 2208, 2184, 2160, 2136, 2111, 2087, 2063, 2038, 2014, 1990, 1965, 1941, 1917, 1892, 1868, 1843, 1819, 1794, 1770, 1745, 1721, 1696, 1671, 1647, 1622, 1597, 1573, 1548, 1523, 1499, 1474, 1449, 1425, 1400, 1375, 1350, 1326, 1301, 1276, 1251, 1226, 1201, 1177, 1152, 1127, 1102, 1077, 1052, 1027, 1002, 977, 952, 927, 902, 877, 852, 827, 802, 777, 752, 727, 702, 677, 652, 627, 602, 577, 552, 527, 502, 477, 452, 427, 401, 376, 351, 326, 301, 276, 251, 226, 201, 175, 150, 125, 100, 75, 50, 25];
// voice.h
pub static mut langopts_tab: [MNEM_TAB; 22] = [MNEM_TAB { mnem: c!("apostrophe"), value: 272 }, MNEM_TAB { mnem: c!("brackets"), value: 268 }, MNEM_TAB { mnem: c!("bracketsAnnounced"), value: 273 }, MNEM_TAB { mnem: c!("dict_min"), value: V_DICTMIN }, MNEM_TAB { mnem: c!("dictrules"), value: V_DICTRULES }, MNEM_TAB { mnem: c!("intonation"), value: V_INTONATION }, MNEM_TAB { mnem: c!("l_dieresis"), value: 256 }, MNEM_TAB { mnem: c!("l_prefix"), value: 258 }, MNEM_TAB { mnem: c!("l_regressive_v"), value: 259 }, MNEM_TAB { mnem: c!("l_unpronouncable"), value: 260 }, MNEM_TAB { mnem: c!("l_sonorant_min"), value: 261 }, MNEM_TAB { mnem: c!("lowercaseSentence"), value: V_LOWERCASE_SENTENCE }, MNEM_TAB { mnem: c!("numbers"), value: V_NUMBERS }, MNEM_TAB { mnem: c!("spellingStress"), value: V_SPELLINGSTRESS }, MNEM_TAB { mnem: c!("stressAdd"), value: V_STRESSADD }, MNEM_TAB { mnem: c!("stressAmp"), value: V_STRESSAMP }, MNEM_TAB { mnem: c!("stressLength"), value: V_STRESSLENGTH }, MNEM_TAB { mnem: c!("stressOpt"), value: V_STRESSOPT }, MNEM_TAB { mnem: c!("stressRule"), value: V_STRESSRULE }, MNEM_TAB { mnem: c!("tunes"), value: V_TUNES }, MNEM_TAB { mnem: c!("words"), value: V_WORDGAP }, MNEM_TAB { mnem: null_mut(), value: 0 }];
pub static mut keyword_tab: [MNEM_TAB; 25] = [MNEM_TAB { mnem: c!("name"), value: V_NAME }, MNEM_TAB { mnem: c!("language"), value: V_LANGUAGE }, MNEM_TAB { mnem: c!("gender"), value: V_GENDER }, MNEM_TAB { mnem: c!("variants"), value: V_VARIANTS }, MNEM_TAB { mnem: c!("formant"), value: V_FORMANT }, MNEM_TAB { mnem: c!("pitch"), value: V_PITCH }, MNEM_TAB { mnem: c!("phonemes"), value: V_PHONEMES }, MNEM_TAB { mnem: c!("dictionary"), value: V_DICTIONARY }, MNEM_TAB { mnem: c!("replace"), value: V_REPLACE }, MNEM_TAB { mnem: c!("echo"), value: V_ECHO }, MNEM_TAB { mnem: c!("flutter"), value: V_FLUTTER }, MNEM_TAB { mnem: c!("roughness"), value: V_ROUGHNESS }, MNEM_TAB { mnem: c!("clarity"), value: V_CLARITY }, MNEM_TAB { mnem: c!("tone"), value: V_TONE }, MNEM_TAB { mnem: c!("voicing"), value: V_VOICING }, MNEM_TAB { mnem: c!("breath"), value: V_BREATH }, MNEM_TAB { mnem: c!("breathw"), value: V_BREATHW }, MNEM_TAB { mnem: c!("mbrola"), value: V_MBROLA }, MNEM_TAB { mnem: c!("consonants"), value: V_CONSONANTS }, MNEM_TAB { mnem: c!("klatt"), value: V_KLATT }, MNEM_TAB { mnem: c!("fast_test2"), value: V_FAST }, MNEM_TAB { mnem: c!("speed"), value: V_SPEED }, MNEM_TAB { mnem: c!("maintainer"), value: V_MAINTAINER }, MNEM_TAB { mnem: c!("status"), value: V_STATUS }, MNEM_TAB { mnem: null_mut(), value: 0 }];
