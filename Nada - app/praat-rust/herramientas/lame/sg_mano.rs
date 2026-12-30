
fn vale(gfp: &lame_global_flags) -> bool { is_lame_global_flags_valid(Some(gfp)) != 0 }
/// Las estructuras internas, si gfp y ellas son válidas.
fn dentro(gfp: &lame_global_flags) -> Option<&lame_internal_flags> {
    if !vale(gfp) { return None; }
    let gfc = gfp.internal_flags.as_deref();
    if is_lame_internal_flags_valid(gfc) != 0 { gfc } else { None }
}

pub fn lame_set_in_samplerate(gfp: &mut lame_global_flags, in_samplerate: i32) -> i32 {
    if !vale(gfp) || in_samplerate < 1 { return -1; }
    gfp.samplerate_in = in_samplerate; 0
}
pub fn lame_set_num_channels(gfp: &mut lame_global_flags, num_channels: i32) -> i32 {
    if !vale(gfp) || 2 < num_channels || 0 >= num_channels { return -1; }
    gfp.num_channels = num_channels; 0
}
pub fn lame_set_out_samplerate(gfp: &mut lame_global_flags, out_samplerate: i32) -> i32 {
    if !vale(gfp) { return -1; }
    if out_samplerate != 0 { let mut v = 0; if SmpFrqIndex(out_samplerate, &mut v) < 0 { return -1; } }
    gfp.samplerate_out = out_samplerate; 0
}
pub fn lame_set_ogg(_gfp: &mut lame_global_flags, _ogg: i32) -> i32 { -1 }
pub fn lame_get_ogg(_gfp: &lame_global_flags) -> i32 { 0 }
pub fn lame_set_quality(gfp: &mut lame_global_flags, quality: i32) -> i32 {
    if !vale(gfp) { return -1; }
    gfp.quality = quality.clamp(0, 9); 0
}
pub fn lame_set_mode(gfp: &mut lame_global_flags, mode: MPEG_mode) -> i32 {
    if !vale(gfp) || mode >= MPEG_mode::MAX_INDICATOR { return -1; }
    gfp.mode = mode; 0
}
pub fn lame_get_mode(gfp: &lame_global_flags) -> MPEG_mode {
    if vale(gfp) { debug_assert!(gfp.mode < MPEG_mode::MAX_INDICATOR); return gfp.mode; }
    MPEG_mode::NOT_SET
}
pub fn lame_set_mode_automs(gfp: &mut lame_global_flags, mode_automs: i32) -> i32 {
    if !vale(gfp) || 0 > mode_automs || 1 < mode_automs { return -1; }
    lame_set_mode(gfp, MPEG_mode::JOINT_STEREO); 0
}
pub fn lame_get_mode_automs(_gfp: &lame_global_flags) -> i32 { 1 }
/// Praat compila LAME sin DECODE_ON_THE_FLY.
pub fn lame_set_decode_on_the_fly(_gfp: &mut lame_global_flags, _decode_on_the_fly: i32) -> i32 { -1 }
pub fn lame_set_findPeakSample(gfp: &mut lame_global_flags, arg: i32) -> i32 { lame_set_decode_on_the_fly(gfp, arg) }
pub fn lame_get_findPeakSample(gfp: &lame_global_flags) -> i32 { lame_get_decode_on_the_fly(gfp) }
pub fn lame_set_ReplayGain_input(gfp: &mut lame_global_flags, arg: i32) -> i32 { lame_set_findReplayGain(gfp, arg) }
pub fn lame_get_ReplayGain_input(gfp: &lame_global_flags) -> i32 { lame_get_findReplayGain(gfp) }
pub fn lame_set_ReplayGain_decode(gfp: &mut lame_global_flags, arg: i32) -> i32 {
    if lame_set_decode_on_the_fly(gfp, arg) < 0 || lame_set_findReplayGain(gfp, arg) < 0 { -1 } else { 0 }
}
pub fn lame_get_ReplayGain_decode(gfp: &lame_global_flags) -> i32 {
    (lame_get_decode_on_the_fly(gfp) > 0 && lame_get_findReplayGain(gfp) > 0) as i32
}
pub fn lame_set_errorf(gfp: &mut lame_global_flags, func: lame_report_function) -> i32 { if !vale(gfp) { return -1; } gfp.report.errorf = func; 0 }
pub fn lame_set_debugf(gfp: &mut lame_global_flags, func: lame_report_function) -> i32 { if !vale(gfp) { return -1; } gfp.report.debugf = func; 0 }
pub fn lame_set_msgf(gfp: &mut lame_global_flags, func: lame_report_function) -> i32 { if !vale(gfp) { return -1; } gfp.report.msgf = func; 0 }
pub fn lame_set_brate(gfp: &mut lame_global_flags, brate: i32) -> i32 {
    if !vale(gfp) { return -1; }
    gfp.brate = brate;
    if brate > 320 { gfp.disable_reservoir = 1; }
    0
}
pub fn lame_set_padding_type(_gfp: &mut lame_global_flags, _padding_type: Padding_type) -> i32 { 0 }
pub fn lame_get_padding_type(_gfp: &lame_global_flags) -> Padding_type { Padding_type::PAD_ADJUST }
pub fn lame_set_strict_ISO(gfp: &mut lame_global_flags, val: i32) -> i32 {
    if !vale(gfp) || val < buffer_constraint::MDB_DEFAULT as i32 || (buffer_constraint::MDB_MAXIMUM as i32) < val { return -1; }
    gfp.strict_ISO = val; 0
}
pub fn lame_set_experimentalX(gfp: &mut lame_global_flags, experimentalX: i32) -> i32 {
    if !vale(gfp) { return -1; }
    lame_set_quant_comp(gfp, experimentalX);
    lame_set_quant_comp_short(gfp, experimentalX);
    0
}
pub fn lame_get_experimentalX(gfp: &lame_global_flags) -> i32 { lame_get_quant_comp(gfp) }
pub fn lame_set_VBR(gfp: &mut lame_global_flags, VBR: vbr_mode) -> i32 {
    if !vale(gfp) || vbr_mode::vbr_max_indicator <= VBR { return -1; }
    gfp.VBR = VBR; 0
}
pub fn lame_get_VBR(gfp: &lame_global_flags) -> vbr_mode {
    if vale(gfp) { debug_assert!(gfp.VBR < vbr_mode::vbr_max_indicator); return gfp.VBR; }
    vbr_mode::vbr_off
}
/// VBR quality level: 0 = highest, 9 = lowest
pub fn lame_set_VBR_q(gfp: &mut lame_global_flags, VBR_q: i32) -> i32 {
    if !vale(gfp) { return -1; }
    let ret = if 0 > VBR_q || 9 < VBR_q { -1 } else { 0 };
    gfp.VBR_q = VBR_q.clamp(0, 9);
    gfp.VBR_q_frac = 0.0;
    ret
}
pub fn lame_get_VBR_q(gfp: &lame_global_flags) -> i32 {
    if vale(gfp) { debug_assert!(0 <= gfp.VBR_q && 10 > gfp.VBR_q); return gfp.VBR_q; }
    0
}
pub fn lame_set_VBR_quality(gfp: &mut lame_global_flags, mut VBR_q: f32) -> i32 {
    if !vale(gfp) { return -1; }
    let mut ret = 0;
    if 0.0 > VBR_q { ret = -1; VBR_q = 0.0; }
    if 9.999 < VBR_q as f64 { ret = -1; VBR_q = 9.999; }
    gfp.VBR_q = VBR_q as i32;
    gfp.VBR_q_frac = VBR_q - gfp.VBR_q as f32;
    ret
}
pub fn lame_get_VBR_quality(gfp: &lame_global_flags) -> f32 { if vale(gfp) { gfp.VBR_q as f32 + gfp.VBR_q_frac } else { 0.0 } }
pub fn lame_set_athaa_loudapprox(_gfp: &mut lame_global_flags, _athaa_loudapprox: i32) -> i32 { 0 }
pub fn lame_get_athaa_loudapprox(_gfp: &lame_global_flags) -> i32 { 2 }
pub fn lame_set_cwlimit(_gfp: &mut lame_global_flags, _cwlimit: i32) -> i32 { 0 }
pub fn lame_get_cwlimit(_gfp: &lame_global_flags) -> i32 { 0 }
pub fn lame_set_allow_diff_short(gfp: &mut lame_global_flags, allow_diff_short: i32) -> i32 {
    if !vale(gfp) { return -1; }
    gfp.short_blocks = if allow_diff_short != 0 { short_block_t::short_block_allowed } else { short_block_t::short_block_coupled }; 0
}
pub fn lame_get_allow_diff_short(gfp: &lame_global_flags) -> i32 { (vale(gfp) && gfp.short_blocks == short_block_t::short_block_allowed) as i32 }
pub fn lame_set_useTemporal(gfp: &mut lame_global_flags, useTemporal: i32) -> i32 {
    if vale(gfp) && 0 <= useTemporal && useTemporal <= 1 { gfp.useTemporal = useTemporal; return 0; }
    -1
}
pub fn lame_set_interChRatio(gfp: &mut lame_global_flags, ratio: f32) -> i32 {
    if vale(gfp) && 0.0 <= ratio && ratio <= 1.0 { gfp.interChRatio = ratio; return 0; }
    -1
}
pub fn lame_get_interChRatio(gfp: &lame_global_flags) -> f32 {
    if vale(gfp) { debug_assert!((0.0 <= gfp.interChRatio && gfp.interChRatio <= 1.0) || gfp.interChRatio == -1.0); return gfp.interChRatio; }
    0.0
}
pub fn lame_set_substep(gfp: &mut lame_global_flags, method: i32) -> i32 {
    if vale(gfp) && 0 <= method && method <= 7 { gfp.substep_shaping = method; return 0; }
    -1
}
pub fn lame_get_substep(gfp: &lame_global_flags) -> i32 {
    if vale(gfp) { debug_assert!(0 <= gfp.substep_shaping && gfp.substep_shaping <= 7); return gfp.substep_shaping; }
    0
}
/// scalefactors scale
pub fn lame_set_sfscale(gfp: &mut lame_global_flags, val: i32) -> i32 { if !vale(gfp) { return -1; } gfp.noise_shaping = if val != 0 { 2 } else { 1 }; 0 }
pub fn lame_get_sfscale(gfp: &lame_global_flags) -> i32 { (vale(gfp) && gfp.noise_shaping == 2) as i32 }
pub fn lame_set_no_short_blocks(gfp: &mut lame_global_flags, no_short_blocks: i32) -> i32 {
    if vale(gfp) && 0 <= no_short_blocks && no_short_blocks <= 1 {
        gfp.short_blocks = if no_short_blocks != 0 { short_block_t::short_block_dispensed } else { short_block_t::short_block_allowed };
        return 0;
    }
    -1
}
pub fn lame_get_no_short_blocks(gfp: &lame_global_flags) -> i32 {
    if !vale(gfp) { return -1; }
    match gfp.short_blocks { short_block_t::short_block_not_set => -1, short_block_t::short_block_dispensed => 1, _ => 0 }
}
pub fn lame_set_force_short_blocks(gfp: &mut lame_global_flags, short_blocks: i32) -> i32 {
    if !vale(gfp) || 0 > short_blocks || 1 < short_blocks { return -1; }
    if short_blocks == 1 { gfp.short_blocks = short_block_t::short_block_forced; }
    else if gfp.short_blocks == short_block_t::short_block_forced { gfp.short_blocks = short_block_t::short_block_allowed; }
    0
}
pub fn lame_get_force_short_blocks(gfp: &lame_global_flags) -> i32 {
    if !vale(gfp) { return -1; }
    match gfp.short_blocks { short_block_t::short_block_not_set => -1, short_block_t::short_block_forced => 1, _ => 0 }
}
pub fn lame_set_short_threshold(gfp: &mut lame_global_flags, lrm: f32, s: f32) -> i32 {
    if !vale(gfp) { return -1; }
    lame_set_short_threshold_lrm(gfp, lrm);
    lame_set_short_threshold_s(gfp, s);
    0
}
pub fn lame_set_emphasis(gfp: &mut lame_global_flags, emphasis: i32) -> i32 {
    if vale(gfp) && 0 <= emphasis && emphasis < 4 { gfp.emphasis = emphasis; return 0; }
    -1
}
pub fn lame_get_emphasis(gfp: &lame_global_flags) -> i32 {
    if vale(gfp) { debug_assert!(0 <= gfp.emphasis && gfp.emphasis < 4); return gfp.emphasis; }
    0
}
pub fn lame_get_framesize(gfp: &lame_global_flags) -> i32 { dentro(gfp).map_or(0, |gfc| 576 * gfc.cfg.mode_gr) }
/// bytes that may still be written by lame_encode_flush
pub fn lame_get_size_mp3buffer(gfp: &lame_global_flags) -> i32 {
    dentro(gfp).map_or(0, |gfc| { let mut size = 0; compute_flushbits(gfc, &mut size); size })
}
pub fn lame_get_AudiophileGain(_gfp: &lame_global_flags) -> i32 { 0 }
/// LAME's estimate of the total number of frames to be encoded; only valid if calling program set num_samples. En Windows, unsigned long tiene 32 bits.
pub fn lame_get_totalframes(gfp: &lame_global_flags) -> i32 {
    let Some(gfc) = dentro(gfp) else { return 0 };
    let cfg = &gfc.cfg;
    let pcm_samples_per_frame = (576 * cfg.mode_gr) as u32;
    let mut pcm_samples_to_encode = gfp.num_samples;
    if pcm_samples_to_encode == u32::MAX { return 0; }   // unknown
    let mut frames;
    if cfg.samplerate_in != cfg.samplerate_out {
        // resampling, estimate new samples_to_encode
        let mut resampled = 0.0f64;
        if cfg.samplerate_in > 0 {
            resampled = pcm_samples_to_encode as f64;
            resampled *= cfg.samplerate_out as f64;
            resampled /= cfg.samplerate_in as f64;
        }
        if resampled <= 0.0 { return 0; }
        let frames_f = (resampled / pcm_samples_per_frame as f64).floor();
        if frames_f >= (i32::MAX - 2) as f64 { return 0; }
        frames = frames_f as i32;
        resampled -= (frames as u32).wrapping_mul(pcm_samples_per_frame) as f64;
        pcm_samples_to_encode = resampled.ceil() as u32;
    } else {
        frames = (pcm_samples_to_encode / pcm_samples_per_frame) as i32;
        pcm_samples_to_encode = pcm_samples_to_encode.wrapping_sub((frames as u32).wrapping_mul(pcm_samples_per_frame));
    }
    pcm_samples_to_encode = pcm_samples_to_encode.wrapping_add(576);
    let mut end_padding = pcm_samples_per_frame - pcm_samples_to_encode % pcm_samples_per_frame;
    if end_padding < 576 { end_padding += pcm_samples_per_frame; }
    pcm_samples_to_encode += end_padding;
    frames += (pcm_samples_to_encode / pcm_samples_per_frame) as i32;
    frames
}
pub fn lame_set_preset(gfp: &mut lame_global_flags, preset: i32) -> i32 {
    if !vale(gfp) { return -1; }
    gfp.preset = preset;
    apply_preset(gfp, preset, 1)
}
pub fn lame_set_asm_optimizations(gfp: &mut lame_global_flags, optim: i32, mode: i32) -> i32 {
    if !vale(gfp) { return -1; }
    let mode = (mode == 1) as i32;
    if optim == asm_optimizations::MMX as i32 { gfp.asm_optimizations.mmx = mode; }
    else if optim == asm_optimizations::AMD_3DNOW as i32 { gfp.asm_optimizations.amd3dnow = mode; }
    else if optim == asm_optimizations::SSE as i32 { gfp.asm_optimizations.sse = mode; }
    optim
}
pub fn lame_set_write_id3tag_automatic(gfp: &mut lame_global_flags, v: i32) { if vale(gfp) { gfp.write_id3tag_automatic = v; } }
pub fn lame_set_tune(gfp: &mut lame_global_flags, val: f32) { if vale(gfp) { gfp.tune_value_a = val; gfp.tune = 1; } }
pub fn lame_set_msfix(gfp: &mut lame_global_flags, msfix: f64) { if vale(gfp) { gfp.msfix = msfix as f32; } }
pub fn lame_set_preset_expopts(_gfp: &mut lame_global_flags, _preset_expopts: i32) -> i32 { 0 }
pub fn lame_set_preset_notune(_gfp: &mut lame_global_flags, _preset_notune: i32) -> i32 { 0 }

fn calc_maximum_input_samples_for_buffer_size(gfc: &lame_internal_flags, buffer_size: usize) -> i32 {
    let cfg = &gfc.cfg;
    let pcm_samples_per_frame = 576 * cfg.mode_gr;
    let mut kbps = if cfg.samplerate_out < 16000 { 64 } else if cfg.samplerate_out < 32000 { 160 } else { 320 };
    if cfg.free_format != 0 || cfg.vbr == vbr_mode::vbr_off { kbps = cfg.avg_bitrate; }
    let pad = 1;
    let bpf = (cfg.version + 1) * 72000 * kbps / cfg.samplerate_out + pad;
    let frames_per_buffer = (buffer_size / bpf as usize) as i32;
    let ratio = cfg.samplerate_in as f64 / cfg.samplerate_out as f64;
    ((pcm_samples_per_frame * frames_per_buffer) as f64 * ratio) as i32
}
pub fn lame_get_maximum_number_of_samples(gfp: &lame_global_flags, buffer_size: usize) -> i32 {
    dentro(gfp).map_or(lame_errorcodes_t::LAME_GENERICERROR as i32, |gfc| calc_maximum_input_samples_for_buffer_size(gfc, buffer_size))
}
