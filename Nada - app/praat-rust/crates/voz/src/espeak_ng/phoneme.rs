// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/phoneme.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2017 Reece H. Dunn
use super::apoyo::*;
use super::tipos::*;
#[allow(unused_imports)] use super::case::*;
#[allow(unused_imports)] use super::categories::*;
#[allow(unused_imports)] use super::common::*;
#[allow(unused_imports)] use super::compiledict::*;
#[allow(unused_imports)] use super::dictionary::*;
#[allow(unused_imports)] use super::encoding::*;
#[allow(unused_imports)] use super::error::*;
#[allow(unused_imports)] use super::espeak_api::*;
#[allow(unused_imports)] use super::intonation::*;
#[allow(unused_imports)] use super::klatt::*;
#[allow(unused_imports)] use super::langopts::*;
#[allow(unused_imports)] use super::mnemonics::*;
#[allow(unused_imports)] use super::numbers::*;
#[allow(unused_imports)] use super::phonemelist::*;
#[allow(unused_imports)] use super::proplist::*;
#[allow(unused_imports)] use super::readclause::*;
#[allow(unused_imports)] use super::setlengths::*;
#[allow(unused_imports)] use super::soundicon::*;
#[allow(unused_imports)] use super::speech::*;
#[allow(unused_imports)] use super::ssml::*;
#[allow(unused_imports)] use super::synthdata::*;
#[allow(unused_imports)] use super::synthesize::*;
#[allow(unused_imports)] use super::tr_languages::*;
#[allow(unused_imports)] use super::translate::*;
#[allow(unused_imports)] use super::translateword::*;
#[allow(unused_imports)] use super::voices::*;
#[allow(unused_imports)] use super::wavegen::*;




/// phoneme.cpp:29
pub unsafe fn phoneme_feature_from_string(mut feature: *mut i8) -> i32 {
    if feature.is_null() || (strlen(feature) != 3) {
        return inv;
    }
    return ((((*feature.offset(0)) as i32) << 16) | (((*feature.offset(1)) as i32) << 8)) | ((*feature.offset(2)) as i32);
}

/// phoneme.cpp:36
pub unsafe fn phoneme_add_feature(mut phoneme: *mut PHONEME_TAB, mut feature: i32) -> i32 {
    if phoneme.is_null() {
        return EINVAL;
    }
    match feature {
        nas => {
            (*phoneme).type_ = phNASAL as u8;
        }
        stp | afr => {
            (*phoneme).type_ = phSTOP as u8;
        }
        frc | apr => {
            (*phoneme).type_ = phFRICATIVE as u8;
        }
        flp => {
            (*phoneme).type_ = phVSTOP as u8;
        }
        trl => {
            (*phoneme).phflags |= phTRILL;
        }
        clk | ejc | imp | lat => {}
        vwl => {
            (*phoneme).type_ = phVOWEL as u8;
        }
        sib => {
            (*phoneme).phflags |= phSIBILANT;
        }
        blb => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_BILABIAL << 16) as u32;
        }
        lbd => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_LABIODENTAL << 16) as u32;
        }
        dnt => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_DENTAL << 16) as u32;
        }
        alv => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_ALVEOLAR << 16) as u32;
        }
        rfx => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_RETROFLEX << 16) as u32;
        }
        pla => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_PALATO_ALVEOLAR << 16) as u32;
        }
        pal => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_PALATAL << 16) as u32;
            (*phoneme).phflags |= phPALATAL;
        }
        vel => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_VELAR << 16) as u32;
        }
        lbv => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_LABIO_VELAR << 16) as u32;
        }
        uvl => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_UVULAR << 16) as u32;
        }
        phr => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_PHARYNGEAL << 16) as u32;
        }
        glt => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_GLOTTAL << 16) as u32;
        }
        bld => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_BILABIAL << 16) as u32;
        }
        alp => {
            (*phoneme).phflags &= (!phARTICULATION) as u32;
            (*phoneme).phflags |= (phPLACE_PALATO_ALVEOLAR << 16) as u32;
            (*phoneme).phflags |= phPALATAL;
        }
        vcd => {
            (*phoneme).phflags |= phVOICED;
        }
        vls => {
            (*phoneme).phflags |= phVOICELESS;
        }
        hgh | smh | umd | mid | lmd | sml | low => {}
        fnt | cnt | bck => {}
        unr | rnd => {}
        lgl | idt | apc | lmn => {}
        egs | igs => {}
        brv | slv | stv | crv | glc => {}
        ptr | cmp | mrd | lrd => {}
        syl => {}
        nsy => {
            (*phoneme).phflags |= phNONSYLLABIC;
        }
        asp | nrs | lrs | unx => {}
        pzd => {
            (*phoneme).phflags |= phPALATAL;
        }
        vzd | fzd | nzd | rzd => {}
        atr | rtr => {}
        fts | lns => {}
        est | hlg => {}
        elg | lng => {
            (*phoneme).phflags |= phLONG;
        }
        _ => {
            return ENS_UNKNOWN_PHONEME_FEATURE;
        }
    }
    return ENS_OK;
}
