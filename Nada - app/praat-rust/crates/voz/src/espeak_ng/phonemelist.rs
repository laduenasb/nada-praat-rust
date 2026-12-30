// SPDX-License-Identifier: GPL-3.0-or-later
//! external/espeak/phonemelist.cpp de Praat 7.0.04, traducido entero con generar/espeak.py. No editar a mano.
//! Copyright (C) 2005 to 2014 by Jonathan Duddington
//! email: jonsd@users.sourceforge.net
//! Copyright (C) 2015-2016 Reece H. Dunn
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
#[allow(unused_imports)] use super::phoneme::*;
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


static mut pause_phonemes: [u8; 8] = [0, phonPAUSE_VSHORT as u8, phonPAUSE_SHORT as u8, phonPAUSE as u8, phonPAUSE_LONG as u8, phonGLOTTALSTOP as u8, phonPAUSE_LONG as u8, phonPAUSE_LONG as u8];

/// phonemelist.cpp:53
unsafe fn SubstitutePhonemes(mut plist_out: *mut PHONEME_LIST) -> i32 {
    let mut ix: i32 = 0;
    let mut k: i32 = 0;
    let mut replace_flags: i32 = 0;
    let mut n_plist_out: i32 = 0;
    let mut word_end: bool = false;
    let mut plist2: *mut PHONEME_LIST2 = null_mut();
    let mut next: *mut PHONEME_TAB = null_mut();
    let mut deleted_sourceix: i32 = -1;
    ix = 0;
    while (ix < n_ph_list2) && (n_plist_out < N_PHONEME_LIST) {
        'c2: {
            plist2 = a0(&raw mut ph_list2).offset(ix as isize);
            if deleted_sourceix != (-1) {
                (*plist2).sourceix = deleted_sourceix as u16;
                deleted_sourceix = -1;
            }
            if ((*plist2).phcode as i32) == phonSWITCH {
                SelectPhonemeTable((*plist2).tone_ph as i32);
            }
            if (((*plist2).synthflags as i32) & SFLAG_SWITCHED_LANG) == 0 {
                if ix < (n_ph_list2 - 1) {
                    next = *a0(&raw mut phoneme_tab).offset((*a0(&raw mut ph_list2).offset((ix + 1) as isize)).phcode as isize);
                }
                word_end = false;
                if ((ix == (n_ph_list2 - 1)) || ((*plist2.offset(1)).sourceix != 0)) || ((next != (0 as isize as *mut PHONEME_TAB)) && (((*next).type_ as i32) == phPAUSE)) {
                    word_end = true;
                }
                k = 0;
                'l3: while k < n_replace_phonemes {
                    'c4: {
                        if ((*plist2).phcode as i32) == ((*a0(&raw mut replace_phonemes).offset(k as isize)).old_ph as i32) {
                            replace_flags = (*a0(&raw mut replace_phonemes).offset(k as isize)).type_ as i32;
                            if ((replace_flags & 1) != 0) && (word_end == false) {
                                break 'c4;
                            }
                            if ((replace_flags & 2) != 0) && ((((*plist2).stresslevel as i32) & 0x7) > 3) {
                                break 'c4;
                            }
                            if ((replace_flags & 4) != 0) && (((*plist2).sourceix as i32) == 0) {
                                break 'c4;
                            }
                            (*plist2).phcode = (*a0(&raw mut replace_phonemes).offset(k as isize)).new_ph;
                            if (((*plist2).stresslevel as i32) > 1) && (((*(*a0(&raw mut phoneme_tab).offset((*plist2).phcode as isize))).phflags & phUNSTRESSED) != 0) {
                                (*plist2).stresslevel = 0;
                            }
                            break 'l3;
                        }
                    }
                    k += 1;
                }
                if ((*plist2).phcode as i32) == 0 {
                    deleted_sourceix = (*plist2).sourceix as i32;
                    break 'c2;
                }
            }
            memcpy(plist_out.offset(n_plist_out as isize) as *mut u8, plist2 as *mut u8, size_of::<PHONEME_LIST2>() as u64);
            (*plist_out.offset(n_plist_out as isize)).ph = *a0(&raw mut phoneme_tab).offset((*plist2).phcode as isize);
            (*plist_out.offset(n_plist_out as isize)).type_ = (*(*plist_out.offset(n_plist_out as isize)).ph).type_;
            n_plist_out += 1;
        }
        ix += 1;
    }
    return n_plist_out;
}

/// phonemelist.cpp:122
pub unsafe fn MakePhonemeList(mut tr: *mut Translator, mut post_pause: i32, mut start_sentence: bool) {
    let mut ix: i32 = 0;
    let mut j: i32 = 0;
    let mut insert_ph: i32 = 0;
    let mut phlist: *mut PHONEME_LIST = null_mut();
    let mut ph: *mut PHONEME_TAB = null_mut();
    let mut next: *mut PHONEME_TAB = null_mut();
    let mut unstress_count: i32 = 0;
    let mut word_stress: i32 = 0;
    let mut current_phoneme_tab: i32 = 0;
    let mut max_stress: i32 = 0;
    let mut end_sourceix: i32 = 0;
    let mut alternative: i32 = 0;
    let mut delete_count: i32 = 0;
    let mut word_start: i32 = 0;
    let mut phdata: PHONEME_DATA = zeroed();
    let mut start_of_clause: bool = true;
    let mut n_ph_list3: i32 = 0;
    let mut plist3: *mut PHONEME_LIST = null_mut();
    let mut plist3_inserted: *mut PHONEME_LIST = null_mut();
    let mut ph_list3: [PHONEME_LIST; 1000] = [zeroed(); 1000];
    let mut plist2: *mut PHONEME_LIST2 = null_mut();
    let mut worddata: WORD_PH_DATA = zeroed();
    memset((&raw mut worddata) as *mut u8, 0, size_of::<WORD_PH_DATA>() as u64);
    plist2 = a0(&raw mut ph_list2);
    phlist = a0(&raw mut phoneme_list);
    end_sourceix = (*plist2.offset((n_ph_list2 - 1) as isize)).sourceix as i32;
    max_stress = 0;
    j = n_ph_list2 - 3;
    'l1: while j >= 0 {
        if (((*plist2.offset(j as isize)).stresslevel as i32) & 0x7f) > max_stress {
            max_stress = ((*plist2.offset(j as isize)).stresslevel as i32) & 0x7f;
        }
        if ((*plist2.offset(j as isize)).sourceix as i32) != 0 {
            break 'l1;
        }
        j -= 1;
    }
    if max_stress < 4 {
        'l3: while pre(&raw mut j, -1) >= 0 {
            if (((*plist2.offset(j as isize)).synthflags as i32) & SFLAG_PROMOTE_STRESS) != 0 {
                (*plist2.offset(j as isize)).stresslevel = 4;
                break 'l3;
            }
            if ((*plist2.offset(j as isize)).stresslevel as i32) >= 4 {
                break 'l3;
            }
        }
    }
    delete_count = 0;
    current_phoneme_tab = (*tr).phoneme_tab_ix;
    let mut deleted_sourceix: i32 = -1;
    j = 0;
    while j < n_ph_list2 {
        if current_phoneme_tab != (*tr).phoneme_tab_ix {
            (*plist2.offset(j as isize)).synthflags = (((*plist2.offset(j as isize)).synthflags as i32) | SFLAG_SWITCHED_LANG) as u16;
        }
        if delete_count > 0 {
            memcpy(plist2.offset((j - delete_count) as isize) as *mut u8, plist2.offset(j as isize) as *mut u8, size_of::<PHONEME_LIST2>() as u64);
            if deleted_sourceix != (-1) {
                (*plist2.offset((j - delete_count) as isize)).sourceix = deleted_sourceix as u16;
                deleted_sourceix = -1;
            }
        }
        if ((*plist2.offset(j as isize)).phcode as i32) == phonSWITCH {
            if ((((*plist2.offset(j as isize)).synthflags as i32) & SFLAG_EMBEDDED) == 0) && (((((*plist2.offset(j as isize)).tone_ph as i32) == current_phoneme_tab) || (((*plist2.offset((j + 1) as isize)).phcode as i32) == phonSWITCH)) || ((((*plist2.offset((j + 1) as isize)).phcode as i32) == phonPAUSE) && (((*plist2.offset((j + 2) as isize)).phcode as i32) == phonSWITCH))) {
                if (deleted_sourceix == (-1)) && (((*plist2.offset(j as isize)).sourceix as i32) != 0) {
                    deleted_sourceix = (*plist2.offset(j as isize)).sourceix as i32;
                }
                delete_count += 1;
            } else {
                current_phoneme_tab = (*plist2.offset(j as isize)).tone_ph as i32;
            }
        }
        j += 1;
    }
    n_ph_list2 -= delete_count;
    SelectPhonemeTable(current_phoneme_tab);
    let mut regression: i32 = 0;
    if ({ let v_: i32 = (*tr).langopts.param[LOPT_REGRESSIVE_VOICING as usize]; regression = v_; v_ }) != 0 {
        SetRegressiveVoicing(regression, plist2, ph, tr);
    }
    SelectPhonemeTable((*tr).phoneme_tab_ix);
    n_ph_list3 = SubstitutePhonemes(a0(&raw mut ph_list3)) - 2;
    j = 0;
    while (j < n_ph_list3) && (ix < (N_PHONEME_LIST - 3)) {
        if (*a0(&raw mut ph_list3).offset(j as isize)).sourceix != 0 {
            let mut k: i32 = 0;
            let mut nextw: i32 = 0;
            word_stress = 0;
            nextw = j;
            'l7: while nextw < n_ph_list3 {
                if ((*a0(&raw mut ph_list3).offset(nextw as isize)).stresslevel as i32) > word_stress {
                    word_stress = (*a0(&raw mut ph_list3).offset(nextw as isize)).stresslevel as i32;
                }
                nextw += 1;
                if (*a0(&raw mut ph_list3).offset(nextw as isize)).sourceix != 0 {
                    break 'l7;
                }
            }
            k = j;
            while k < nextw {
                (*a0(&raw mut ph_list3).offset(k as isize)).wordstress = word_stress as u8;
                k += 1;
            }
            j = nextw;
        } else {
            j += 1;
        }
    }
    ph = phoneme_tab[phonPAUSE as usize];
    ph_list3[0].ph = ph;
    word_start = 1;
    SelectPhonemeTable((*tr).phoneme_tab_ix);
    j = 0;
    while (insert_ph != 0) || ((j < n_ph_list3) && (ix < (N_PHONEME_LIST - 3))) {
        'c11: {
            plist3 = a0(&raw mut ph_list3).offset(j as isize);
            let mut inserted: bool = false;
            let mut deleted: bool = false;
            if insert_ph != 0 {
                next = *a0(&raw mut phoneme_tab).offset((*plist3).phcode as isize);
                j -= 1;
                plist3 = ({ let v_: *mut PHONEME_LIST = a0(&raw mut ph_list3).offset(j as isize); plist3_inserted = v_; v_ });
                if j > 0 {
                    let mut k: i32 = 0;
                    if word_start > 0 {
                        k = word_start;
                        word_start -= 1;
                    } else {
                        k = 2;
                    }
                    while k <= j {
                        memcpy(a0(&raw mut ph_list3).offset((k - 1) as isize) as *mut u8, a0(&raw mut ph_list3).offset(k as isize) as *mut u8, size_of::<PHONEME_LIST>() as u64);
                        k += 1;
                    }
                }
                memset(plist3.offset(0) as *mut u8, 0, size_of::<PHONEME_LIST>() as u64);
                (*plist3).phcode = insert_ph as u8;
                ph = *a0(&raw mut phoneme_tab).offset(insert_ph as isize);
                (*plist3).ph = ph;
                insert_ph = 0;
                inserted = true;
            } else {
                if ((*plist3).sourceix as i32) != 0 {
                    word_start = j;
                }
                ph = *a0(&raw mut phoneme_tab).offset((*plist3).phcode as isize);
                (*plist3.offset(0)).ph = ph;
                if ((*plist3).phcode as i32) == phonSWITCH {
                    SelectPhonemeTable((*plist3).tone_ph as i32);
                }
                next = *a0(&raw mut phoneme_tab).offset((*plist3.offset(1)).phcode as isize);
                (*plist3.offset(1)).ph = next;
            }
            if ph.is_null() {
                break 'c11;
            }
            InterpretPhoneme(tr, 0x100, plist3, &raw mut phdata, &raw mut worddata);
            if ({ let v_: i32 = phdata.pd_param[pd_CHANGE_NEXTPHONEME as usize]; alternative = v_; v_ }) > 0 {
                (*a0(&raw mut ph_list3).offset((j + 1) as isize)).ph = *a0(&raw mut phoneme_tab).offset(alternative as isize);
                (*a0(&raw mut ph_list3).offset((j + 1) as isize)).phcode = alternative as u8;
                (*a0(&raw mut ph_list3).offset((j + 1) as isize)).type_ = (*(*a0(&raw mut phoneme_tab).offset(alternative as isize))).type_;
                next = *a0(&raw mut phoneme_tab).offset(alternative as isize);
            }
            if (({ let v_: i32 = phdata.pd_param[pd_INSERTPHONEME as usize]; alternative = v_; v_ }) > 0) && (inserted == false) {
                let mut ph2: *mut PHONEME_TAB = null_mut();
                ph2 = ph;
                insert_ph = (*plist3).phcode as i32;
                ph = *a0(&raw mut phoneme_tab).offset(alternative as isize);
                (*plist3).ph = ph;
                (*plist3).phcode = alternative as u8;
                ReInterpretPhoneme(ph, ph2, plist3, tr, &raw mut phdata, &raw mut worddata);
            }
            if ({ let v_: i32 = phdata.pd_param[pd_CHANGEPHONEME as usize]; alternative = v_; v_ }) > 0 {
                let mut ph2: *mut PHONEME_TAB = null_mut();
                ph2 = ph;
                ph = *a0(&raw mut phoneme_tab).offset(alternative as isize);
                (*plist3).ph = ph;
                (*plist3).phcode = alternative as u8;
                if alternative == 1 {
                    deleted = true;
                } else {
                    ReInterpretPhoneme(ph, ph2, plist3, tr, &raw mut phdata, &raw mut worddata);
                }
            }
            if (((*ph).type_ as i32) == phVOWEL) && (deleted == false) {
                if ((*plist3).stresslevel as i32) <= 1 {
                    unstress_count += 1;
                    if ((*tr).langopts.stress_flags & 0x08) != 0 {
                        let mut p: *mut PHONEME_LIST = null_mut();
                        p = plist3.offset(1);
                        'l14: while ((*p).type_ as i32) != phPAUSE {
                            if ((*p).type_ as i32) == phVOWEL {
                                if ((*p).stresslevel as i32) <= 1 {
                                    if ((*plist3).wordstress as i32) < 4 {
                                        (*plist3).stresslevel = 0;
                                    }
                                    if ((*p).wordstress as i32) < 4 {
                                        (*p).stresslevel = 0;
                                    }
                                }
                                break 'l14;
                            }
                            p = p.offset(1);
                        }
                    } else {
                        if (unstress_count > 1) && ((unstress_count & 1) == 0) {
                            if (((*tr).langopts.stress_flags & S_NO_DIM) != 0) || ((word_stress > 3) && (((*plist3.offset(1)).sourceix as i32) != 0)) {
                                unstress_count = 1;
                            } else {
                                (*plist3).stresslevel = 0;
                            }
                        }
                    }
                } else {
                    unstress_count = 0;
                }
            }
            if (((*plist3.offset(1)).synthflags as i32) & SFLAG_LENGTHEN) != 0 {
                static mut types_double: [i8; 5] = [phFRICATIVE as i8, phVFRICATIVE as i8, phNASAL as i8, phLIQUID as i8, 0];
                if (j > 0) && (!(strchr(a0(&raw mut types_double), (*next).type_ as i32)).is_null()) {
                    insert_ph = (*next).code as i32;
                    (*plist3.offset(1)).synthflags = (((*plist3.offset(1)).synthflags as i32) ^ SFLAG_LENGTHEN) as u16;
                }
            }
            if ((*plist3.offset(1)).sourceix as i32) != 0 {
                let mut x: i32 = 0;
                if ((*tr).langopts.vowel_pause != 0) && (((*ph).type_ as i32) != phPAUSE) {
                    if (((*ph).type_ as i32) != phVOWEL) && (((*tr).langopts.vowel_pause & 0x200) != 0) {
                        insert_ph = phonPAUSE_NOLINK;
                    }
                    if ((*next).type_ as i32) == phVOWEL {
                        if ({ let v_: i32 = (*tr).langopts.vowel_pause & 0x0c; x = v_; v_ }) != 0 {
                            if x == 0xc {
                                insert_ph = phonPAUSE_NOLINK;
                            } else {
                                insert_ph = phonPAUSE_VSHORT;
                            }
                        }
                        if (((*ph).type_ as i32) == phVOWEL) && (({ let v_: i32 = (*tr).langopts.vowel_pause & 0x03; x = v_; v_ }) != 0) {
                            if x == 2 {
                                insert_ph = phonPAUSE_SHORT;
                            } else {
                                insert_ph = phonPAUSE_VSHORT;
                            }
                        }
                        if (((*plist3.offset(1)).stresslevel as i32) >= 4) && (((*tr).langopts.vowel_pause & 0x100) != 0) {
                            insert_ph = phonPAUSE_SHORT;
                        }
                    }
                }
                if (plist3 != plist3_inserted) && (ix > 0) {
                    if ({ let v_: i32 = (*tr).langopts.word_gap & 0x7; x = v_; v_ }) != 0 {
                        if (x > 1) || ((insert_ph != phonPAUSE_SHORT) && (insert_ph != phonPAUSE_NOLINK)) {
                            insert_ph = (*a0(&raw mut pause_phonemes).offset(x as isize)) as i32;
                        }
                    }
                    if option_wordgap > 0 {
                        insert_ph = phonPAUSE_LONG;
                    }
                }
            }
            (*plist3.offset(2)).ph = *a0(&raw mut phoneme_tab).offset((*plist3.offset(2)).phcode as isize);
            if (insert_ph == 0) && (phdata.pd_param[pd_APPENDPHONEME as usize] != 0) {
                insert_ph = phdata.pd_param[pd_APPENDPHONEME as usize];
            }
            if deleted == false {
                (*phlist.offset(ix as isize)).ph = ph;
                (*phlist.offset(ix as isize)).type_ = (*ph).type_;
                (*phlist.offset(ix as isize)).env = PITCHfall as u8;
                (*phlist.offset(ix as isize)).synthflags = (*plist3).synthflags;
                (*phlist.offset(ix as isize)).stresslevel = (((*plist3).stresslevel as i32) & 0xf) as u8;
                (*phlist.offset(ix as isize)).wordstress = (*plist3).wordstress;
                (*phlist.offset(ix as isize)).tone_ph = (*plist3).tone_ph;
                (*phlist.offset(ix as isize)).sourceix = 0;
                (*phlist.offset(ix as isize)).phcode = (*ph).code;
                if ((*plist3).sourceix as i32) != 0 {
                    (*phlist.offset(ix as isize)).sourceix = (*plist3).sourceix;
                    (*phlist.offset(ix as isize)).newword = PHLIST_START_OF_WORD as u8;
                    if start_sentence {
                        (*phlist.offset(ix as isize)).newword = (((*phlist.offset(ix as isize)).newword as i32) | PHLIST_START_OF_SENTENCE) as u8;
                        start_sentence = false;
                    }
                    if start_of_clause {
                        (*phlist.offset(ix as isize)).newword = (((*phlist.offset(ix as isize)).newword as i32) | PHLIST_START_OF_CLAUSE) as u8;
                        start_of_clause = false;
                    }
                } else {
                    (*phlist.offset(ix as isize)).newword = 0;
                }
                (*phlist.offset(ix as isize)).length = (phdata.pd_param[i_SET_LENGTH as usize] * 2) as u32;
                if ((((*ph).code as i32) == phonPAUSE_LONG) && (option_wordgap > 0)) && (((*plist3.offset(1)).sourceix as i32) != 0) {
                    (*phlist.offset(ix as isize)).ph = phoneme_tab[phonPAUSE_SHORT as usize];
                    (*phlist.offset(ix as isize)).length = (option_wordgap * 14) as u32;
                }
                if (((((((*ph).type_ as i32) == phVOWEL) || (((*ph).type_ as i32) == phLIQUID)) || (((*ph).type_ as i32) == phNASAL)) || (((*ph).type_ as i32) == phVSTOP)) || (((*ph).type_ as i32) == phVFRICATIVE)) || (((*ph).phflags & phPREVOICE) != 0) {
                    (*phlist.offset(ix as isize)).length = 128;
                    (*phlist.offset(ix as isize)).env = PITCHfall as u8;
                }
                (*phlist.offset(ix as isize)).prepause = 0;
                (*phlist.offset(ix as isize)).amp = 20;
                (*phlist.offset(ix as isize)).pitch1 = 255;
                (*phlist.offset(ix as isize)).pitch2 = 255;
                ix += 1;
            }
        }
        j += 1;
    }
    (*phlist.offset(ix as isize)).newword = PHLIST_END_OF_CLAUSE as u8;
    (*phlist.offset(ix as isize)).phcode = phonPAUSE as u8;
    (*phlist.offset(ix as isize)).type_ = phPAUSE as u8;
    (*phlist.offset(ix as isize)).length = post_pause as u32;
    (*phlist.offset(ix as isize)).sourceix = end_sourceix as u16;
    (*phlist.offset(ix as isize)).synthflags = 0;
    (*phlist.offset(ix as isize)).prepause = 0;
    (*phlist.offset(post(&raw mut ix, 1) as isize)).ph = phoneme_tab[phonPAUSE as usize];
    (*phlist.offset(ix as isize)).newword = 0;
    (*phlist.offset(ix as isize)).phcode = phonPAUSE as u8;
    (*phlist.offset(ix as isize)).type_ = phPAUSE as u8;
    (*phlist.offset(ix as isize)).length = 0;
    (*phlist.offset(ix as isize)).sourceix = 0;
    (*phlist.offset(ix as isize)).synthflags = 0;
    (*phlist.offset(ix as isize)).prepause = 0;
    (*phlist.offset(post(&raw mut ix, 1) as isize)).ph = phoneme_tab[phonPAUSE_SHORT as usize];
    n_phoneme_list = ix;
    SelectPhonemeTable((*tr).phoneme_tab_ix);
}

/// phonemelist.cpp:503
unsafe fn SetRegressiveVoicing(mut regression: i32, mut plist2: *mut PHONEME_LIST2, mut ph: *mut PHONEME_TAB, mut tr: *mut Translator) {
    let mut type_: i32 = 0;
    let mut stop_propagation: bool = false;
    let mut voicing: i32 = 0;
    {
        let mut j: i32 = n_ph_list2 - 1;
        while j >= 0 {
            'c2: {
                if ((*plist2.offset(j as isize)).phcode as i32) == phonSWITCH {
                    let mut k: i32 = 0;
                    k = j - 1;
                    'l3: while k >= 0 {
                        if ((*plist2.offset(k as isize)).phcode as i32) == phonSWITCH {
                            break 'l3;
                        }
                        k -= 1;
                    }
                    if k >= 0 {
                        SelectPhonemeTable((*plist2.offset(k as isize)).tone_ph as i32);
                    } else {
                        SelectPhonemeTable((*tr).phoneme_tab_ix);
                    }
                }
                ph = *a0(&raw mut phoneme_tab).offset((*plist2.offset(j as isize)).phcode as isize);
                if ph.is_null() {
                    break 'c2;
                }
                if (((*plist2.offset(j as isize)).synthflags as i32) & SFLAG_SWITCHED_LANG) != 0 {
                    stop_propagation = false;
                    voicing = 0;
                    if (regression & 0x100) != 0 {
                        voicing = 1;
                    }
                    break 'c2;
                }
                type_ = (*ph).type_ as i32;
                if (regression & 0x2) != 0 {
                    if (((*ph).mnemonic & 0xff) == (b'v' as u32)) || (((*ph).mnemonic & 0xff) == (b'R' as u32)) {
                        stop_propagation = true;
                        if (regression & 0x10) != 0 {
                            voicing = 0;
                        }
                    }
                }
                if (type_ == phSTOP) || (type_ == phFRICATIVE) {
                    if (voicing == 0) && ((regression & 0xf) != 0) {
                        voicing = 1;
                    } else if (voicing == 2) && (((*ph).end_type as i32) != 0) {
                        (*plist2.offset(j as isize)).phcode = (*ph).end_type;
                    }
                } else if (type_ == phVSTOP) || (type_ == phVFRICATIVE) {
                    if (voicing == 0) && ((regression & 0xf) != 0) {
                        voicing = 2;
                    } else if (voicing == 1) && (((*ph).end_type as i32) != 0) {
                        (*plist2.offset(j as isize)).phcode = (*ph).end_type;
                    }
                } else {
                    if (regression & 0x8) != 0 {
                        if (type_ == phPAUSE) || (type_ == phVOWEL) {
                            voicing = 0;
                        }
                    } else {
                        voicing = 0;
                    }
                }
                if stop_propagation {
                    voicing = 0;
                    stop_propagation = false;
                }
                if (*plist2.offset(j as isize)).sourceix != 0 {
                    if (regression & 0x04) != 0 {
                        voicing = 0;
                    }
                    if (regression & 0x100) != 0 {
                        if voicing == 0 {
                            voicing = 1;
                        }
                    }
                }
            }
            j -= 1;
        }
    }
}

/// phonemelist.cpp:582
unsafe fn ReInterpretPhoneme(mut ph: *mut PHONEME_TAB, mut ph2: *mut PHONEME_TAB, mut plist3: *mut PHONEME_LIST, mut tr: *mut Translator, mut phdata: *mut PHONEME_DATA, mut worddata: *mut WORD_PH_DATA) {
    if ((*ph).type_ as i32) == phVOWEL {
        (*plist3).synthflags = (((*plist3).synthflags as i32) | SFLAG_SYLLABLE) as u16;
        if ((*ph2).type_ as i32) != phVOWEL {
            (*plist3).stresslevel = 0;
        }
    } else {
        (*plist3).synthflags = (((*plist3).synthflags as i32) & (!SFLAG_SYLLABLE)) as u16;
    }
    InterpretPhoneme(tr, 0x100, plist3, phdata, worddata);
}
