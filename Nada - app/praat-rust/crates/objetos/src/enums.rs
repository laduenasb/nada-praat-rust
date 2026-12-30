// SPDX-License-Identifier: GPL-3.0-or-later
//! Generado por genera.py desde los *_enums.h de Praat. No editar.
#![allow(non_camel_case_types, non_upper_case_globals, clippy::all)]
use praat_melder::abcio::equal_first_insensitive as same;
/// melder/abcio_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kBoolean(pub i32);
impl kBoolean {
    pub const UNDEFINED: Self = Self(-1);
    pub const FALSE_: Self = Self(0);
    pub const TRUE_: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "true", 0 => "false", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "false") { return Self::FALSE_; } if same(s, "true") { return Self::TRUE_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/abcio_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kQuestion(pub i32);
impl kQuestion {
    pub const UNDEFINED: Self = Self(-1);
    pub const NO_: Self = Self(0);
    pub const YES_: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "yes", 0 => "no", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "no") { return Self::NO_; } if same(s, "yes") { return Self::YES_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/abcio_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kExistence(pub i32);
impl kExistence {
    pub const UNDEFINED: Self = Self(-1);
    pub const ABSENT: Self = Self(0);
    pub const EXISTS: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "exists", 0 => "absent", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "absent") { return Self::ABSENT; } if same(s, "exists") { return Self::EXISTS; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/melder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMelder_number(pub i32);
impl kMelder_number {
    pub const UNDEFINED: Self = Self(-1);
    pub const EQUAL_TO: Self = Self(1);
    pub const NOT_EQUAL_TO: Self = Self(2);
    pub const LESS_THAN: Self = Self(3);
    pub const LESS_THAN_OR_EQUAL_TO: Self = Self(4);
    pub const GREATER_THAN: Self = Self(5);
    pub const GREATER_THAN_OR_EQUAL_TO: Self = Self(6);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(6);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 6 => "greater than or equal to", 5 => "greater than", 4 => "less than or equal to", 3 => "less than", 2 => "not equal to", 1 => "equal to", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "equal to") { return Self::EQUAL_TO; } if same(s, "not equal to") { return Self::NOT_EQUAL_TO; } if same(s, "less than") { return Self::LESS_THAN; } if same(s, "less than or equal to") { return Self::LESS_THAN_OR_EQUAL_TO; } if same(s, "greater than") { return Self::GREATER_THAN; } if same(s, "greater than or equal to") { return Self::GREATER_THAN_OR_EQUAL_TO; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/melder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMelder_string(pub i32);
impl kMelder_string {
    pub const UNDEFINED: Self = Self(-1);
    pub const EQUAL_TO: Self = Self(1);
    pub const NOT_EQUAL_TO: Self = Self(2);
    pub const CONTAINS: Self = Self(3);
    pub const DOES_NOT_CONTAIN: Self = Self(4);
    pub const STARTS_WITH: Self = Self(5);
    pub const DOES_NOT_START_WITH: Self = Self(6);
    pub const ENDS_WITH: Self = Self(7);
    pub const DOES_NOT_END_WITH: Self = Self(8);
    pub const CONTAINS_WORD: Self = Self(9);
    pub const DOES_NOT_CONTAIN_WORD: Self = Self(10);
    pub const CONTAINS_WORD_STARTING_WITH: Self = Self(11);
    pub const DOES_NOT_CONTAIN_WORD_STARTING_WITH: Self = Self(12);
    pub const CONTAINS_WORD_ENDING_WITH: Self = Self(13);
    pub const DOES_NOT_CONTAIN_WORD_ENDING_WITH: Self = Self(14);
    pub const CONTAINS_INK: Self = Self(15);
    pub const DOES_NOT_CONTAIN_INK: Self = Self(16);
    pub const CONTAINS_INK_STARTING_WITH: Self = Self(17);
    pub const DOES_NOT_CONTAIN_INK_STARTING_WITH: Self = Self(18);
    pub const CONTAINS_INK_ENDING_WITH: Self = Self(19);
    pub const DOES_NOT_CONTAIN_INK_ENDING_WITH: Self = Self(20);
    pub const MATCH_REGEXP: Self = Self(21);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(21);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 21 => "matches (regex)", 20 => "does not contain ink ending with", 19 => "contains ink ending with", 18 => "does not contain ink starting with", 17 => "contains ink starting with", 16 => "does not contain ink equal to", 15 => "contains ink equal to", 14 => "does not contain a word ending with", 13 => "contains a word ending with", 12 => "does not contain a word starting with", 11 => "contains a word starting with", 10 => "does not contain a word equal to", 9 => "contains a word equal to", 8 => "does not end with", 7 => "ends with", 6 => "does not start with", 5 => "starts with", 4 => "does not contain", 3 => "contains", 2 => "is not equal to", 1 => "is equal to", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "is equal to") { return Self::EQUAL_TO; } if same(s, "is not equal to") { return Self::NOT_EQUAL_TO; } if same(s, "contains") { return Self::CONTAINS; } if same(s, "does not contain") { return Self::DOES_NOT_CONTAIN; } if same(s, "starts with") { return Self::STARTS_WITH; } if same(s, "does not start with") { return Self::DOES_NOT_START_WITH; } if same(s, "ends with") { return Self::ENDS_WITH; } if same(s, "does not end with") { return Self::DOES_NOT_END_WITH; } if same(s, "contains a word equal to") { return Self::CONTAINS_WORD; } if same(s, "does not contain a word equal to") { return Self::DOES_NOT_CONTAIN_WORD; } if same(s, "contains a word starting with") { return Self::CONTAINS_WORD_STARTING_WITH; } if same(s, "does not contain a word starting with") { return Self::DOES_NOT_CONTAIN_WORD_STARTING_WITH; } if same(s, "contains a word ending with") { return Self::CONTAINS_WORD_ENDING_WITH; } if same(s, "does not contain a word ending with") { return Self::DOES_NOT_CONTAIN_WORD_ENDING_WITH; } if same(s, "contains ink equal to") { return Self::CONTAINS_INK; } if same(s, "does not contain ink equal to") { return Self::DOES_NOT_CONTAIN_INK; } if same(s, "contains ink starting with") { return Self::CONTAINS_INK_STARTING_WITH; } if same(s, "does not contain ink starting with") { return Self::DOES_NOT_CONTAIN_INK_STARTING_WITH; } if same(s, "contains ink ending with") { return Self::CONTAINS_INK_ENDING_WITH; } if same(s, "does not contain ink ending with") { return Self::DOES_NOT_CONTAIN_INK_ENDING_WITH; } if same(s, "matches (regex)") { return Self::MATCH_REGEXP; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/melder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMelder_textInputEncoding(pub i32);
impl kMelder_textInputEncoding {
    pub const UNDEFINED: Self = Self(-1);
    pub const UTF8: Self = Self(1);
    pub const UTF8_THEN_ISO_LATIN1: Self = Self(2);
    pub const ISO_LATIN1: Self = Self(3);
    pub const UTF8_THEN_WINDOWS_LATIN1: Self = Self(4);
    pub const WINDOWS_LATIN1: Self = Self(5);
    pub const UTF8_THEN_MACROMAN: Self = Self(6);
    pub const MACROMAN: Self = Self(7);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(7);
    pub const DEFAULT: Self = Self(4);
    pub fn text(self) -> &'static str { match self.0 { 7 => "MacRoman", 6 => "try UTF-8, then MacRoman", 5 => "Windows Latin-1", 4 => "try UTF-8, then Windows Latin-1", 3 => "ISO Latin-1", 2 => "try UTF-8, then ISO Latin-1", 1 => "UTF-8", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "UTF-8") { return Self::UTF8; } if same(s, "try UTF-8, then ISO Latin-1") { return Self::UTF8_THEN_ISO_LATIN1; } if same(s, "ISO Latin-1") { return Self::ISO_LATIN1; } if same(s, "try UTF-8, then Windows Latin-1") { return Self::UTF8_THEN_WINDOWS_LATIN1; } if same(s, "Windows Latin-1") { return Self::WINDOWS_LATIN1; } if same(s, "try UTF-8, then MacRoman") { return Self::UTF8_THEN_MACROMAN; } if same(s, "MacRoman") { return Self::MACROMAN; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/melder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMelder_textOutputEncoding(pub i32);
impl kMelder_textOutputEncoding {
    pub const UNDEFINED: Self = Self(-1);
    pub const UTF8: Self = Self(1);
    pub const UTF16: Self = Self(2);
    pub const ASCII_THEN_UTF16: Self = Self(3);
    pub const ISO_LATIN1_THEN_UTF16: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 4 => "try ISO Latin-1, then UTF-16", 3 => "try ASCII, then UTF-16", 2 => "UTF-16", 1 => "UTF-8", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "UTF-8") { return Self::UTF8; } if same(s, "UTF-16") { return Self::UTF16; } if same(s, "try ASCII, then UTF-16") { return Self::ASCII_THEN_UTF16; } if same(s, "try ISO Latin-1, then UTF-16") { return Self::ISO_LATIN1_THEN_UTF16; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/melder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMelder_asynchronicityLevel(pub i32);
impl kMelder_asynchronicityLevel {
    pub const UNDEFINED: Self = Self(-1);
    pub const SYNCHRONOUS: Self = Self(0);
    pub const CALLING_BACK: Self = Self(1);
    pub const INTERRUPTABLE: Self = Self(2);
    pub const ASYNCHRONOUS: Self = Self(3);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 3 => "asynchronous (anything)", 2 => "interruptable (Escape key stops playing)", 1 => "calling back (view running cursor)", 0 => "synchronous (nothing)", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "synchronous (nothing)") { return Self::SYNCHRONOUS; } if same(s, "calling back (view running cursor)") { return Self::CALLING_BACK; } if same(s, "interruptable (Escape key stops playing)") { return Self::INTERRUPTABLE; } if same(s, "asynchronous (anything)") { return Self::ASYNCHRONOUS; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/melder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMelder_inputSoundSystem(pub i32);
impl kMelder_inputSoundSystem {
    pub const UNDEFINED: Self = Self(-1);
    pub const MME_VIA_PORTAUDIO: Self = Self(1);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 1 => "MME via PortAudio", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "MME via PortAudio") { return Self::MME_VIA_PORTAUDIO; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// melder/melder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMelder_outputSoundSystem(pub i32);
impl kMelder_outputSoundSystem {
    pub const UNDEFINED: Self = Self(-1);
    pub const MME: Self = Self(1);
    pub const MME_VIA_PORTAUDIO: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "MME via PortAudio", 1 => "MME", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "MME") { return Self::MME; } if same(s, "MME via PortAudio") { return Self::MME_VIA_PORTAUDIO; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/DataGui_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kDataGui_writeNameAtTop(pub i32);
impl kDataGui_writeNameAtTop {
    pub const UNDEFINED: Self = Self(-1);
    pub const NO_: Self = Self(0);
    pub const FAR_: Self = Self(1);
    pub const NEAR_: Self = Self(2);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "near", 1 => "far", 0 => "no", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "no") { return Self::NO_; } if same(s, "far") { return Self::FAR_; } if same(s, "near") { return Self::NEAR_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphics_font(pub i32);
impl kGraphics_font {
    pub const UNDEFINED: Self = Self(-1);
    pub const HELVETICA: Self = Self(0);
    pub const TIMES: Self = Self(1);
    pub const COURIER: Self = Self(2);
    pub const PALATINO: Self = Self(3);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 3 => "Palatino", 2 => "Courier", 1 => "Times", 0 => "Helvetica", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Helvetica") { return Self::HELVETICA; } if same(s, "Times") { return Self::TIMES; } if same(s, "Courier") { return Self::COURIER; } if same(s, "Palatino") { return Self::PALATINO; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphics_horizontalAlignment(pub i32);
impl kGraphics_horizontalAlignment {
    pub const UNDEFINED: Self = Self(-1);
    pub const LEFT: Self = Self(0);
    pub const CENTRE: Self = Self(1);
    pub const RIGHT: Self = Self(2);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "right", 1 => "centre", 0 => "left", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "left") { return Self::LEFT; } if same(s, "centre") { return Self::CENTRE; } if same(s, "center") { return Self::CENTRE; } if same(s, "right") { return Self::RIGHT; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphics_resolution(pub i32);
impl kGraphics_resolution {
    pub const UNDEFINED: Self = Self(-1);
    pub const DPI_90: Self = Self(0);
    pub const DPI_96: Self = Self(1);
    pub const DPI_100: Self = Self(2);
    pub const DPI_119: Self = Self(2);
    pub const DPI_120: Self = Self(3);
    pub const DPI_150: Self = Self(4);
    pub const DPI_180: Self = Self(5);
    pub const DPI_200: Self = Self(6);
    pub const DPI_204: Self = Self(7);
    pub const DPI_300: Self = Self(8);
    pub const DPI_360: Self = Self(9);
    pub const DPI_600: Self = Self(10);
    pub const DPI_690: Self = Self(11);
    pub const DPI_720: Self = Self(12);
    pub const DPI_900: Self = Self(13);
    pub const DPI_1200: Self = Self(14);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(14);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 14 => "1200 dpi", 13 => "900 dpi", 12 => "720 dpi", 11 => "690 dpi", 10 => "600 dpi", 9 => "360 dpi", 8 => "300 dpi", 7 => "204 dpi", 6 => "200 dpi", 5 => "180 dpi", 4 => "150 dpi", 3 => "120 dpi", 2 => "100 dpi", 1 => "96 dpi", 0 => "90 dpi", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "90 dpi") { return Self::DPI_90; } if same(s, "96 dpi") { return Self::DPI_96; } if same(s, "100 dpi") { return Self::DPI_100; } if same(s, "119 dpi") { return Self::DPI_119; } if same(s, "120 dpi") { return Self::DPI_120; } if same(s, "150 dpi") { return Self::DPI_150; } if same(s, "180 dpi") { return Self::DPI_180; } if same(s, "200 dpi") { return Self::DPI_200; } if same(s, "204 dpi") { return Self::DPI_204; } if same(s, "300 dpi") { return Self::DPI_300; } if same(s, "360 dpi") { return Self::DPI_360; } if same(s, "600 dpi") { return Self::DPI_600; } if same(s, "690 dpi") { return Self::DPI_690; } if same(s, "720 dpi") { return Self::DPI_720; } if same(s, "900 dpi") { return Self::DPI_900; } if same(s, "1200 dpi") { return Self::DPI_1200; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphics_colourScale(pub i32);
impl kGraphics_colourScale {
    pub const UNDEFINED: Self = Self(-1);
    pub const GREY: Self = Self(0);
    pub const BLUE_TO_RED: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "blue to red", 0 => "grey", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "grey") { return Self::GREY; } if same(s, "blue to red") { return Self::BLUE_TO_RED; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphicsPostscript_spots(pub i32);
impl kGraphicsPostscript_spots {
    pub const UNDEFINED: Self = Self(-1);
    pub const FINE: Self = Self(0);
    pub const PHOTOCOPYABLE: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "photocopyable", 0 => "finest", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "finest") { return Self::FINE; } if same(s, "photocopyable") { return Self::PHOTOCOPYABLE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphicsPostscript_paperSize(pub i32);
impl kGraphicsPostscript_paperSize {
    pub const UNDEFINED: Self = Self(-1);
    pub const A4: Self = Self(0);
    pub const A3: Self = Self(1);
    pub const US_LETTER: Self = Self(2);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 2 => "US Letter", 1 => "A3", 0 => "A4", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "A4") { return Self::A4; } if same(s, "A3") { return Self::A3; } if same(s, "US Letter") { return Self::US_LETTER; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphicsPostscript_orientation(pub i32);
impl kGraphicsPostscript_orientation {
    pub const UNDEFINED: Self = Self(-1);
    pub const PORTRAIT: Self = Self(0);
    pub const LANDSCAPE: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "landscape", 0 => "portrait", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "portrait") { return Self::PORTRAIT; } if same(s, "landscape") { return Self::LANDSCAPE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphicsPostscript_fontChoiceStrategy(pub i32);
impl kGraphicsPostscript_fontChoiceStrategy {
    pub const UNDEFINED: Self = Self(-1);
    pub const AUTOMATIC: Self = Self(0);
    pub const LINOTYPE: Self = Self(1);
    pub const MONOTYPE: Self = Self(2);
    pub const PS_MONOTYPE: Self = Self(3);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 3 => "PS Monotype", 2 => "Monotype", 1 => "Linotype", 0 => "automatic", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "automatic") { return Self::AUTOMATIC; } if same(s, "Linotype") { return Self::LINOTYPE; } if same(s, "Monotype") { return Self::MONOTYPE; } if same(s, "PS Monotype") { return Self::PS_MONOTYPE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Graphics_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphics_cjkFontStyle(pub i32);
impl kGraphics_cjkFontStyle {
    pub const UNDEFINED: Self = Self(-1);
    pub const CHINESE: Self = Self(0);
    pub const JAPANESE: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "Japanese", 0 => "Chinese", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Chinese") { return Self::CHINESE; } if same(s, "Japanese") { return Self::JAPANESE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/ManPage_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kManPage_type(pub i32);
impl kManPage_type {
    pub const UNDEFINED: Self = Self(-1);
    pub const INTRO: Self = Self(1);
    pub const ENTRY: Self = Self(2);
    pub const NORMAL: Self = Self(3);
    pub const LIST_ITEM: Self = Self(4);
    pub const TERM: Self = Self(5);
    pub const DEFINITION: Self = Self(6);
    pub const CODE: Self = Self(7);
    pub const PROTOTYPE: Self = Self(8);
    pub const EQUATION: Self = Self(9);
    pub const PICTURE: Self = Self(10);
    pub const SCRIPT: Self = Self(11);
    pub const LIST_ITEM1: Self = Self(12);
    pub const LIST_ITEM2: Self = Self(13);
    pub const LIST_ITEM3: Self = Self(14);
    pub const TERM1: Self = Self(15);
    pub const TERM2: Self = Self(16);
    pub const TERM3: Self = Self(17);
    pub const DEFINITION1: Self = Self(18);
    pub const DEFINITION2: Self = Self(19);
    pub const DEFINITION3: Self = Self(20);
    pub const CODE1: Self = Self(21);
    pub const CODE2: Self = Self(22);
    pub const CODE3: Self = Self(23);
    pub const CODE4: Self = Self(24);
    pub const CODE5: Self = Self(25);
    pub const CAPTION: Self = Self(26);
    pub const QUOTE: Self = Self(27);
    pub const QUOTE1: Self = Self(28);
    pub const QUOTE2: Self = Self(29);
    pub const QUOTE3: Self = Self(30);
    pub const SUBHEADER: Self = Self(31);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(31);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 31 => "subheader", 30 => "quote3", 29 => "quote2", 28 => "quote1", 27 => "quote", 26 => "caption", 25 => "code5", 24 => "code4", 23 => "code3", 22 => "code2", 21 => "code1", 20 => "definition3", 19 => "definition2", 18 => "definition1", 17 => "term3", 16 => "term2", 15 => "term1", 14 => "list_item3", 13 => "list_item2", 12 => "list_item1", 11 => "script", 10 => "picture", 9 => "formula", 8 => "prototype", 7 => "code", 6 => "definition", 5 => "term", 4 => "list_item", 3 => "normal", 2 => "entry", 1 => "intro", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "intro") { return Self::INTRO; } if same(s, "entry") { return Self::ENTRY; } if same(s, "normal") { return Self::NORMAL; } if same(s, "list_item") { return Self::LIST_ITEM; } if same(s, "term") { return Self::TERM; } if same(s, "tag") { return Self::TERM; } if same(s, "definition") { return Self::DEFINITION; } if same(s, "code") { return Self::CODE; } if same(s, "prototype") { return Self::PROTOTYPE; } if same(s, "formula") { return Self::EQUATION; } if same(s, "picture") { return Self::PICTURE; } if same(s, "script") { return Self::SCRIPT; } if same(s, "list_item1") { return Self::LIST_ITEM1; } if same(s, "list_item2") { return Self::LIST_ITEM2; } if same(s, "list_item3") { return Self::LIST_ITEM3; } if same(s, "term1") { return Self::TERM1; } if same(s, "tag1") { return Self::TERM1; } if same(s, "term2") { return Self::TERM2; } if same(s, "tag2") { return Self::TERM2; } if same(s, "term3") { return Self::TERM3; } if same(s, "tag3") { return Self::TERM3; } if same(s, "definition1") { return Self::DEFINITION1; } if same(s, "definition2") { return Self::DEFINITION2; } if same(s, "definition3") { return Self::DEFINITION3; } if same(s, "code1") { return Self::CODE1; } if same(s, "code2") { return Self::CODE2; } if same(s, "code3") { return Self::CODE3; } if same(s, "code4") { return Self::CODE4; } if same(s, "code5") { return Self::CODE5; } if same(s, "caption") { return Self::CAPTION; } if same(s, "quote") { return Self::QUOTE; } if same(s, "quote1") { return Self::QUOTE1; } if same(s, "quote2") { return Self::QUOTE2; } if same(s, "quote3") { return Self::QUOTE3; } if same(s, "subheader") { return Self::SUBHEADER; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Ui_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kUi_realVectorFormat(pub i32);
impl kUi_realVectorFormat {
    pub const UNDEFINED: Self = Self(-1);
    pub const WHITESPACE_SEPARATED_: Self = Self(1);
    pub const FORMULA_: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "(formula)", 1 => "(whitespace-separated)", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "(whitespace-separated)") { return Self::WHITESPACE_SEPARATED_; } if same(s, "(formula)") { return Self::FORMULA_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Ui_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kUi_integerVectorFormat(pub i32);
impl kUi_integerVectorFormat {
    pub const UNDEFINED: Self = Self(-1);
    pub const WHITESPACE_SEPARATED_: Self = Self(1);
    pub const RANGES_: Self = Self(2);
    pub const FORMULA_: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 3 => "(formula)", 2 => "(ranges)", 1 => "(whitespace-separated)", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "(whitespace-separated)") { return Self::WHITESPACE_SEPARATED_; } if same(s, "(ranges)") { return Self::RANGES_; } if same(s, "(formula)") { return Self::FORMULA_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Ui_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kUi_realMatrixFormat(pub i32);
impl kUi_realMatrixFormat {
    pub const UNDEFINED: Self = Self(-1);
    pub const ONE_ROW_PER_LINE_: Self = Self(1);
    pub const FORMULA_: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "(formula)", 1 => "(one row per line)", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "(one row per line)") { return Self::ONE_ROW_PER_LINE_; } if same(s, "(formula)") { return Self::FORMULA_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sys/Ui_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kUi_stringArrayFormat(pub i32);
impl kUi_stringArrayFormat {
    pub const UNDEFINED: Self = Self(-1);
    pub const WHITESPACE_SEPARATED_: Self = Self(1);
    pub const COMMA_SEPARATED_: Self = Self(2);
    pub const SEMICOLON_SEPARATED_: Self = Self(3);
    pub const PIPE_SEPARATED_: Self = Self(4);
    pub const ONE_PER_LINE_: Self = Self(5);
    pub const FORMULA_: Self = Self(6);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(6);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 6 => "(formula)", 5 => "(one per line)", 4 => "(pipe-separated)", 3 => "(semicolon-separated)", 2 => "(comma-separated)", 1 => "(whitespace-separated)", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "(whitespace-separated)") { return Self::WHITESPACE_SEPARATED_; } if same(s, "(comma-separated)") { return Self::COMMA_SEPARATED_; } if same(s, "(semicolon-separated)") { return Self::SEMICOLON_SEPARATED_; } if same(s, "(pipe-separated)") { return Self::PIPE_SEPARATED_; } if same(s, "(one per line)") { return Self::ONE_PER_LINE_; } if same(s, "(formula)") { return Self::FORMULA_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwsys/Graphics_extensions_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphicsMatrixCellDrawingOrder(pub i32);
impl kGraphicsMatrixCellDrawingOrder {
    pub const UNDEFINED: Self = Self(-1);
    pub const ROWS: Self = Self(1);
    pub const COLUMNS: Self = Self(2);
    pub const INCREASING_VALUES: Self = Self(3);
    pub const DECREASING_VALUES: Self = Self(4);
    pub const RANDOM: Self = Self(5);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(5);
    pub const DEFAULT: Self = Self(5);
    pub fn text(self) -> &'static str { match self.0 { 5 => "random", 4 => "decreasing values", 3 => "increasing values", 2 => "columns", 1 => "rows", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "rows") { return Self::ROWS; } if same(s, "columns") { return Self::COLUMNS; } if same(s, "increasing values") { return Self::INCREASING_VALUES; } if same(s, "decreasing values") { return Self::DECREASING_VALUES; } if same(s, "random") { return Self::RANDOM; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwsys/Graphics_extensions_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGraphicsMatrixOrigin(pub i32);
impl kGraphicsMatrixOrigin {
    pub const UNDEFINED: Self = Self(-1);
    pub const TOP_LEFT: Self = Self(1);
    pub const TOP_RIGHT: Self = Self(2);
    pub const BOTTOM_LEFT: Self = Self(3);
    pub const BOTTOM_RIGHT: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(4);
    pub fn text(self) -> &'static str { match self.0 { 4 => "bottom-right", 3 => "bottom-left", 2 => "top-right", 1 => "top-left", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "top-left") { return Self::TOP_LEFT; } if same(s, "top-right") { return Self::TOP_RIGHT; } if same(s, "bottom-left") { return Self::BOTTOM_LEFT; } if same(s, "bottom-right") { return Self::BOTTOM_RIGHT; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwsys/MATTypes_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMAT_TYPE(pub i32);
impl kMAT_TYPE {
    pub const UNDEFINED: Self = Self(-1);
    pub const GENERAL: Self = Self(1);
    pub const SYMMETRIC: Self = Self(2);
    pub const TRIDIAGONAL: Self = Self(3);
    pub const SYMMETRIC_TRIDIAGONAL: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 4 => "symmetric tridiagonal", 3 => "tridiagonal", 2 => "symmetric", 1 => "general", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "general") { return Self::GENERAL; } if same(s, "symmetric") { return Self::SYMMETRIC; } if same(s, "tridiagonal") { return Self::TRIDIAGONAL; } if same(s, "symmetric tridiagonal") { return Self::SYMMETRIC_TRIDIAGONAL; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwsys/NMF_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kNMF_Initialization(pub i32);
impl kNMF_Initialization {
    pub const UNDEFINED: Self = Self(-1);
    pub const RANDOM_UNIFORM: Self = Self(1);
    pub const SVD_ABS_NEGATIVES: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "SVDAbsNegatives", 1 => "RandomUniform", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "RandomUniform") { return Self::RANDOM_UNIFORM; } if same(s, "SVDAbsNegatives") { return Self::SVD_ABS_NEGATIVES; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwsys/SlopeSelector_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSlopeSelector_method(pub i32);
impl kSlopeSelector_method {
    pub const UNDEFINED: Self = Self(-1);
    pub const THEILSEN: Self = Self(1);
    pub const SIEGEL: Self = Self(2);
    pub const LEAST_SQUARES: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 3 => "Least squares", 2 => "Siegel", 1 => "Theil-Sen", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Theil-Sen") { return Self::THEILSEN; } if same(s, "Siegel") { return Self::SIEGEL; } if same(s, "Least squares") { return Self::LEAST_SQUARES; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwsys/strings_sorting_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kStrings_sorting(pub i32);
impl kStrings_sorting {
    pub const UNDEFINED: Self = Self(-1);
    pub const NONE: Self = Self(0);
    pub const ALPHABETICAL: Self = Self(1);
    pub const NUMBER_AWARE: Self = Self(2);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "number-aware", 1 => "alphabetical", 0 => "None", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "None") { return Self::NONE; } if same(s, "alphabetical") { return Self::ALPHABETICAL; } if same(s, "number-aware") { return Self::NUMBER_AWARE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Experiment_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kExperiment_randomize(pub i32);
impl kExperiment_randomize {
    pub const UNDEFINED: Self = Self(-1);
    pub const CYCLIC_NON_RANDOM: Self = Self(0);
    pub const PERMUTE_ALL: Self = Self(1);
    pub const PERMUTE_BALANCED: Self = Self(2);
    pub const PERMUTE_BALANCED_NO_DOUBLETS: Self = Self(3);
    pub const WITH_REPLACEMENT: Self = Self(4);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 4 => "WithReplacement", 3 => "PermuteBalancedNoDoublets", 2 => "PermuteBalanced", 1 => "PermuteAll", 0 => "CyclicNonRandom", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "CyclicNonRandom") { return Self::CYCLIC_NON_RANDOM; } if same(s, "PermuteAll") { return Self::PERMUTE_ALL; } if same(s, "PermuteBalanced") { return Self::PERMUTE_BALANCED; } if same(s, "PermuteBalancedNoDoublets") { return Self::PERMUTE_BALANCED_NO_DOUBLETS; } if same(s, "WithReplacement") { return Self::WITH_REPLACEMENT; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Formant_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kFormant_unit(pub i32);
impl kFormant_unit {
    pub const UNDEFINED: Self = Self(-1);
    pub const HERTZ: Self = Self(0);
    pub const BARK: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "bark", 0 => "hertz", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "hertz") { return Self::HERTZ; } if same(s, "bark") { return Self::BARK; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Pitch_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kPitch_unit(pub i32);
impl kPitch_unit {
    pub const UNDEFINED: Self = Self(-1);
    pub const HERTZ: Self = Self(0);
    pub const HERTZ_LOGARITHMIC: Self = Self(1);
    pub const MEL: Self = Self(2);
    pub const LOG_HERTZ: Self = Self(3);
    pub const SEMITONES_1: Self = Self(4);
    pub const SEMITONES_100: Self = Self(5);
    pub const SEMITONES_200: Self = Self(6);
    pub const SEMITONES_440: Self = Self(7);
    pub const ERB: Self = Self(8);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(8);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 8 => "ERB", 7 => "semitones re 440 Hz", 6 => "semitones re 200 Hz", 5 => "semitones re 100 Hz", 4 => "semitones re 1 Hz", 3 => "logHertz", 2 => "mel", 1 => "Hertz (logarithmic)", 0 => "Hertz", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Hertz") { return Self::HERTZ; } if same(s, "Hertz (logarithmic)") { return Self::HERTZ_LOGARITHMIC; } if same(s, "mel") { return Self::MEL; } if same(s, "logHertz") { return Self::LOG_HERTZ; } if same(s, "semitones re 1 Hz") { return Self::SEMITONES_1; } if same(s, "semitones re 100 Hz") { return Self::SEMITONES_100; } if same(s, "semitones re 200 Hz") { return Self::SEMITONES_200; } if same(s, "semitones re 440 Hz") { return Self::SEMITONES_440; } if same(s, "ERB") { return Self::ERB; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Praat_tests_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kPraatTests(pub i32);
impl kPraatTests {
    pub const UNDEFINED: Self = Self(-1);
    pub const NONE_: Self = Self(0);
    pub const CHECK_RANDOM_1009_2009: Self = Self(1);
    pub const TIME_RANDOM_FRACTION: Self = Self(2);
    pub const TIME_RANDOM_GAUSS: Self = Self(3);
    pub const TIME_SORT: Self = Self(4);
    pub const TIME_INTEGER: Self = Self(5);
    pub const TIME_FLOAT: Self = Self(6);
    pub const TIME_FLOAT_TO_UNSIGNED_BUILTIN: Self = Self(7);
    pub const TIME_FLOAT_TO_UNSIGNED_EXTERN: Self = Self(8);
    pub const TIME_UNSIGNED_TO_FLOAT_BUILTIN: Self = Self(9);
    pub const TIME_UNSIGNED_TO_FLOAT_EXTERN: Self = Self(10);
    pub const TIME_STRING_MELDER_32: Self = Self(11);
    pub const TIME_STRING_MELDER_32_ALLOC: Self = Self(12);
    pub const TIME_STRING_CPP_S: Self = Self(13);
    pub const TIME_STRING_CPP_C: Self = Self(14);
    pub const TIME_STRING_CPP_WS: Self = Self(15);
    pub const TIME_STRING_CPP_WC: Self = Self(16);
    pub const TIME_STRING_CPP_32: Self = Self(17);
    pub const TIME_STRING_CPP_U32STRING: Self = Self(18);
    pub const TIME_STRCPY: Self = Self(19);
    pub const TIME_WCSCPY: Self = Self(20);
    pub const TIME_STR32CPY: Self = Self(21);
    pub const TIME_GRAPHICS_TEXT_TOP: Self = Self(22);
    pub const TIME_UNDEFINED_NUMUNDEFINED: Self = Self(23);
    pub const TIME_UNDEFINED_ISINF_OR_ISNAN: Self = Self(24);
    pub const TIME_UNDEFINED_0x7FF: Self = Self(25);
    pub const TIME_INNER: Self = Self(26);
    pub const TIME_OUTER_NUMMAT: Self = Self(27);
    pub const CHECK_INVFISHERQ: Self = Self(28);
    pub const TIME_AUTOSTRING: Self = Self(29);
    pub const TIME_CHAR32: Self = Self(30);
    pub const TIME_SUM: Self = Self(31);
    pub const TIME_MEAN: Self = Self(32);
    pub const TIME_STDEV: Self = Self(33);
    pub const TIME_ALLOC: Self = Self(34);
    pub const TIME_ALLOC0: Self = Self(35);
    pub const TIME_ZERO: Self = Self(36);
    pub const TIME_MALLOC: Self = Self(37);
    pub const TIME_CALLOC: Self = Self(38);
    pub const TIME_ADD: Self = Self(39);
    pub const TIME_SIN: Self = Self(40);
    pub const TIME_VECADD: Self = Self(41);
    pub const TIME_MATMUL: Self = Self(42);
    pub const THING_AUTO: Self = Self(43);
    pub const FILEINMEMORY_IO: Self = Self(44);
    pub const TIME_MEDIAN: Self = Self(45);
    pub const TIME_SLOPE_SELECTION: Self = Self(46);
    pub const TIME_NS_DATE: Self = Self(47);
    pub const TIME_MELDER_CLOCK: Self = Self(48);
    pub const TIME_STOPWATCH: Self = Self(49);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(49);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 49 => "TimeStopwatch", 48 => "TimeMelderClock", 47 => "TimeNsDate", 46 => "TimeSlopeSelection", 45 => "TimeMedian", 44 => "FileInMemory_io", 43 => "ThingAuto", 42 => "TimeMatMul", 41 => "TimeVecAdd", 40 => "TimeSin", 39 => "TimeAdd", 38 => "TimeCalloc", 37 => "TimeMalloc", 36 => "TimeZero", 35 => "TimeAlloc0", 34 => "TimeAlloc", 33 => "TimeStdev", 32 => "TimeMean", 31 => "TimeSum", 30 => "TimeChar32", 29 => "TimeAutostring", 28 => "invFisherQ(0.003,1,100000)", 27 => "TimeOuter##", 26 => "TimeInner", 25 => "TimeUndefined0x7FF", 24 => "TimeUndefinedIsinfOrIsnan", 23 => "TimeUndefinedNUMundefined", 22 => "TimeGraphicsTextTop", 21 => "TimeStr32cpy", 20 => "TimeWcscpy", 19 => "TimeStrcpy", 18 => "TimeStringC++U32STRING", 17 => "TimeStringC++32", 16 => "TimeStringC++WC", 15 => "TimeStringC++WS", 14 => "TimeStringC++C", 13 => "TimeStringC++S", 12 => "TimeStringMelder32_alloc", 11 => "TimeStringMelder32", 10 => "TimeUnsignedToFloat_extern", 9 => "TimeUnsignedToFloat_builtin", 8 => "TimeFloatToUnsigned_extern", 7 => "TimeFloatToUnsigned_builtin", 6 => "TimeFloat", 5 => "TimeInteger", 4 => "TimeSort", 3 => "TimeRandomGauss", 2 => "TimeRandomFraction", 1 => "CheckRandom1009_2009", 0 => "_", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "_") { return Self::NONE_; } if same(s, "CheckRandom1009_2009") { return Self::CHECK_RANDOM_1009_2009; } if same(s, "TimeRandomFraction") { return Self::TIME_RANDOM_FRACTION; } if same(s, "TimeRandomGauss") { return Self::TIME_RANDOM_GAUSS; } if same(s, "TimeSort") { return Self::TIME_SORT; } if same(s, "TimeInteger") { return Self::TIME_INTEGER; } if same(s, "TimeFloat") { return Self::TIME_FLOAT; } if same(s, "TimeFloatToUnsigned_builtin") { return Self::TIME_FLOAT_TO_UNSIGNED_BUILTIN; } if same(s, "TimeFloatToUnsigned_extern") { return Self::TIME_FLOAT_TO_UNSIGNED_EXTERN; } if same(s, "TimeUnsignedToFloat_builtin") { return Self::TIME_UNSIGNED_TO_FLOAT_BUILTIN; } if same(s, "TimeUnsignedToFloat_extern") { return Self::TIME_UNSIGNED_TO_FLOAT_EXTERN; } if same(s, "TimeStringMelder32") { return Self::TIME_STRING_MELDER_32; } if same(s, "TimeStringMelder32_alloc") { return Self::TIME_STRING_MELDER_32_ALLOC; } if same(s, "TimeStringC++S") { return Self::TIME_STRING_CPP_S; } if same(s, "TimeStringC++C") { return Self::TIME_STRING_CPP_C; } if same(s, "TimeStringC++WS") { return Self::TIME_STRING_CPP_WS; } if same(s, "TimeStringC++WC") { return Self::TIME_STRING_CPP_WC; } if same(s, "TimeStringC++32") { return Self::TIME_STRING_CPP_32; } if same(s, "TimeStringC++U32STRING") { return Self::TIME_STRING_CPP_U32STRING; } if same(s, "TimeStrcpy") { return Self::TIME_STRCPY; } if same(s, "TimeWcscpy") { return Self::TIME_WCSCPY; } if same(s, "TimeStr32cpy") { return Self::TIME_STR32CPY; } if same(s, "TimeGraphicsTextTop") { return Self::TIME_GRAPHICS_TEXT_TOP; } if same(s, "TimeUndefinedNUMundefined") { return Self::TIME_UNDEFINED_NUMUNDEFINED; } if same(s, "TimeUndefinedIsinfOrIsnan") { return Self::TIME_UNDEFINED_ISINF_OR_ISNAN; } if same(s, "TimeUndefined0x7FF") { return Self::TIME_UNDEFINED_0x7FF; } if same(s, "TimeInner") { return Self::TIME_INNER; } if same(s, "TimeOuter##") { return Self::TIME_OUTER_NUMMAT; } if same(s, "invFisherQ(0.003,1,100000)") { return Self::CHECK_INVFISHERQ; } if same(s, "TimeAutostring") { return Self::TIME_AUTOSTRING; } if same(s, "TimeChar32") { return Self::TIME_CHAR32; } if same(s, "TimeSum") { return Self::TIME_SUM; } if same(s, "TimeMean") { return Self::TIME_MEAN; } if same(s, "TimeStdev") { return Self::TIME_STDEV; } if same(s, "TimeAlloc") { return Self::TIME_ALLOC; } if same(s, "TimeAlloc0") { return Self::TIME_ALLOC0; } if same(s, "TimeZero") { return Self::TIME_ZERO; } if same(s, "TimeMalloc") { return Self::TIME_MALLOC; } if same(s, "TimeCalloc") { return Self::TIME_CALLOC; } if same(s, "TimeAdd") { return Self::TIME_ADD; } if same(s, "TimeSin") { return Self::TIME_SIN; } if same(s, "TimeVecAdd") { return Self::TIME_VECADD; } if same(s, "TimeMatMul") { return Self::TIME_MATMUL; } if same(s, "ThingAuto") { return Self::THING_AUTO; } if same(s, "FileInMemory_io") { return Self::FILEINMEMORY_IO; } if same(s, "TimeMedian") { return Self::TIME_MEDIAN; } if same(s, "TimeSlopeSelection") { return Self::TIME_SLOPE_SELECTION; } if same(s, "TimeNsDate") { return Self::TIME_NS_DATE; } if same(s, "TimeMelderClock") { return Self::TIME_MELDER_CLOCK; } if same(s, "TimeStopwatch") { return Self::TIME_STOPWATCH; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Sound_and_Spectrogram_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSound_to_Spectrogram_method(pub i32);
impl kSound_to_Spectrogram_method {
    pub const UNDEFINED: Self = Self(-1);
    pub const FOURIER: Self = Self(1);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 1 => "Fourier", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Fourier") { return Self::FOURIER; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Sound_and_Spectrogram_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSound_to_Spectrogram_windowShape(pub i32);
impl kSound_to_Spectrogram_windowShape {
    pub const UNDEFINED: Self = Self(-1);
    pub const SQUARE: Self = Self(0);
    pub const HAMMING: Self = Self(1);
    pub const BARTLETT: Self = Self(2);
    pub const WELCH: Self = Self(3);
    pub const HANNING: Self = Self(4);
    pub const GAUSSIAN: Self = Self(5);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(5);
    pub const DEFAULT: Self = Self(5);
    pub fn text(self) -> &'static str { match self.0 { 5 => "Gaussian", 4 => "Hanning (sine-squared)", 3 => "Welch (parabolic)", 2 => "Bartlett (triangular)", 1 => "Hamming (raised sine-squared)", 0 => "square (rectangular)", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "square (rectangular)") { return Self::SQUARE; } if same(s, "Hamming (raised sine-squared)") { return Self::HAMMING; } if same(s, "Bartlett (triangular)") { return Self::BARTLETT; } if same(s, "Welch (parabolic)") { return Self::WELCH; } if same(s, "Hanning (sine-squared)") { return Self::HANNING; } if same(s, "Gaussian") { return Self::GAUSSIAN; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Sound_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSound_windowShape(pub i32);
impl kSound_windowShape {
    pub const UNDEFINED: Self = Self(-1);
    pub const RECTANGULAR: Self = Self(0);
    pub const TRIANGULAR: Self = Self(1);
    pub const PARABOLIC: Self = Self(2);
    pub const HANNING: Self = Self(3);
    pub const HAMMING: Self = Self(4);
    pub const GAUSSIAN_1: Self = Self(5);
    pub const GAUSSIAN_2: Self = Self(6);
    pub const GAUSSIAN_3: Self = Self(7);
    pub const GAUSSIAN_4: Self = Self(8);
    pub const GAUSSIAN_5: Self = Self(9);
    pub const KAISER_1: Self = Self(10);
    pub const KAISER_2: Self = Self(11);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(11);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 11 => "Kaiser2", 10 => "Kaiser1", 9 => "Gaussian5", 8 => "Gaussian4", 7 => "Gaussian3", 6 => "Gaussian2", 5 => "Gaussian1", 4 => "Hamming", 3 => "Hanning", 2 => "parabolic", 1 => "triangular", 0 => "rectangular", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "rectangular") { return Self::RECTANGULAR; } if same(s, "triangular") { return Self::TRIANGULAR; } if same(s, "parabolic") { return Self::PARABOLIC; } if same(s, "Hanning") { return Self::HANNING; } if same(s, "Hamming") { return Self::HAMMING; } if same(s, "Gaussian1") { return Self::GAUSSIAN_1; } if same(s, "Gaussian2") { return Self::GAUSSIAN_2; } if same(s, "Gaussian3") { return Self::GAUSSIAN_3; } if same(s, "Gaussian4") { return Self::GAUSSIAN_4; } if same(s, "Gaussian5") { return Self::GAUSSIAN_5; } if same(s, "Kaiser1") { return Self::KAISER_1; } if same(s, "Kaiser2") { return Self::KAISER_2; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Sound_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSounds_convolve_scaling(pub i32);
impl kSounds_convolve_scaling {
    pub const UNDEFINED: Self = Self(-1);
    pub const INTEGRAL: Self = Self(1);
    pub const SUM: Self = Self(2);
    pub const NORMALIZE: Self = Self(3);
    pub const PEAK_099: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(4);
    pub fn text(self) -> &'static str { match self.0 { 4 => "peak 0.99", 3 => "normalize", 2 => "sum", 1 => "integral", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "integral") { return Self::INTEGRAL; } if same(s, "sum") { return Self::SUM; } if same(s, "normalize") { return Self::NORMALIZE; } if same(s, "peak 0.99") { return Self::PEAK_099; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Sound_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSounds_convolve_signalOutsideTimeDomain(pub i32);
impl kSounds_convolve_signalOutsideTimeDomain {
    pub const UNDEFINED: Self = Self(-1);
    pub const ZERO: Self = Self(1);
    pub const SIMILAR: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "similar", 1 => "zero", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "zero") { return Self::ZERO; } if same(s, "similar") { return Self::SIMILAR; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Spectrogram_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSpectrogram_colourMap(pub i32);
impl kSpectrogram_colourMap {
    pub const UNDEFINED: Self = Self(-1);
    pub const GREY: Self = Self(0);
    pub const VIRIDIS: Self = Self(1);
    pub const JET: Self = Self(2);
    pub const HOT: Self = Self(3);
    pub const COOL: Self = Self(4);
    pub const SPRING: Self = Self(5);
    pub const SUMMER: Self = Self(6);
    pub const AUTUMN: Self = Self(7);
    pub const WINTER: Self = Self(8);
    pub const BONE: Self = Self(9);
    pub const COPPER: Self = Self(10);
    pub const PINK: Self = Self(11);
    pub const PARULA: Self = Self(12);
    pub const TURBO: Self = Self(13);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(13);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 13 => "Turbo", 12 => "Parula", 11 => "Pink", 10 => "Copper", 9 => "Bone", 8 => "Winter", 7 => "Autumn", 6 => "Summer", 5 => "Spring", 4 => "Cool", 3 => "Hot", 2 => "Jet", 1 => "Viridis", 0 => "Grey", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Grey") { return Self::GREY; } if same(s, "Viridis") { return Self::VIRIDIS; } if same(s, "Jet") { return Self::JET; } if same(s, "Hot") { return Self::HOT; } if same(s, "Cool") { return Self::COOL; } if same(s, "Spring") { return Self::SPRING; } if same(s, "Summer") { return Self::SUMMER; } if same(s, "Autumn") { return Self::AUTUMN; } if same(s, "Winter") { return Self::WINTER; } if same(s, "Bone") { return Self::BONE; } if same(s, "Copper") { return Self::COPPER; } if same(s, "Pink") { return Self::PINK; } if same(s, "Parula") { return Self::PARULA; } if same(s, "Turbo") { return Self::TURBO; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Vector_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kVector_valueInterpolation(pub i32);
impl kVector_valueInterpolation {
    pub const UNDEFINED: Self = Self(-1);
    pub const NEAREST: Self = Self(0);
    pub const LINEAR: Self = Self(1);
    pub const CUBIC: Self = Self(2);
    pub const SINC70: Self = Self(3);
    pub const SINC700: Self = Self(4);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 4 => "sinc700", 3 => "sinc70", 2 => "cubic", 1 => "linear", 0 => "nearest", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "nearest") { return Self::NEAREST; } if same(s, "linear") { return Self::LINEAR; } if same(s, "cubic") { return Self::CUBIC; } if same(s, "sinc70") { return Self::SINC70; } if same(s, "sinc700") { return Self::SINC700; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// fon/Vector_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kVector_peakInterpolation(pub i32);
impl kVector_peakInterpolation {
    pub const UNDEFINED: Self = Self(-1);
    pub const NONE: Self = Self(0);
    pub const PARABOLIC: Self = Self(1);
    pub const CUBIC: Self = Self(2);
    pub const SINC70: Self = Self(3);
    pub const SINC700: Self = Self(4);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 4 => "sinc700", 3 => "sinc70", 2 => "cubic", 1 => "parabolic", 0 => "none", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "none") { return Self::NONE; } if same(s, "parabolic") { return Self::PARABOLIC; } if same(s, "cubic") { return Self::CUBIC; } if same(s, "sinc70") { return Self::SINC70; } if same(s, "sinc700") { return Self::SINC700; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/ManipulationEditor_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kManipulationEditor_pitchUnits(pub i32);
impl kManipulationEditor_pitchUnits {
    pub const UNDEFINED: Self = Self(-1);
    pub const HERTZ: Self = Self(1);
    pub const SEMITONES: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "semitones re 100 Hz", 1 => "Hertz", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Hertz") { return Self::HERTZ; } if same(s, "semitones re 100 Hz") { return Self::SEMITONES; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/SoundAnalysisArea_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundAnalysisArea_timeStepStrategy(pub i32);
impl kSoundAnalysisArea_timeStepStrategy {
    pub const UNDEFINED: Self = Self(-1);
    pub const AUTOMATIC: Self = Self(1);
    pub const FIXED_: Self = Self(2);
    pub const VIEW_DEPENDENT: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 3 => "view-dependent", 2 => "fixed", 1 => "automatic", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "automatic") { return Self::AUTOMATIC; } if same(s, "fixed") { return Self::FIXED_; } if same(s, "view-dependent") { return Self::VIEW_DEPENDENT; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/SoundAnalysisArea_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundAnalysisArea_pitch_drawingMethod(pub i32);
impl kSoundAnalysisArea_pitch_drawingMethod {
    pub const UNDEFINED: Self = Self(-1);
    pub const CURVE: Self = Self(1);
    pub const SPECKLE: Self = Self(2);
    pub const AUTOMATIC: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 3 => "automatic", 2 => "speckles", 1 => "curve", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "curve") { return Self::CURVE; } if same(s, "speckles") { return Self::SPECKLE; } if same(s, "speckle") { return Self::SPECKLE; } if same(s, "automatic") { return Self::AUTOMATIC; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/SoundAnalysisArea_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundAnalysisArea_pitch_analysisMethod(pub i32);
impl kSoundAnalysisArea_pitch_analysisMethod {
    pub const UNDEFINED: Self = Self(-1);
    pub const FILTERED_AUTOCORRELATION: Self = Self(1);
    pub const RAW_CROSS_CORRELATION: Self = Self(2);
    pub const RAW_AUTOCORRELATION: Self = Self(3);
    pub const FILTERED_CROSS_CORRELATION: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 4 => "filtered cross-correlation", 3 => "raw autocorrelation", 2 => "raw cross-correlation", 1 => "filtered autocorrelation", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "filtered autocorrelation") { return Self::FILTERED_AUTOCORRELATION; } if same(s, "raw cross-correlation") { return Self::RAW_CROSS_CORRELATION; } if same(s, "cross-correlation") { return Self::RAW_CROSS_CORRELATION; } if same(s, "raw autocorrelation") { return Self::RAW_AUTOCORRELATION; } if same(s, "autocorrelation") { return Self::RAW_AUTOCORRELATION; } if same(s, "filtered cross-correlation") { return Self::FILTERED_CROSS_CORRELATION; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/SoundAnalysisArea_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundAnalysisArea_intensity_averagingMethod(pub i32);
impl kSoundAnalysisArea_intensity_averagingMethod {
    pub const UNDEFINED: Self = Self(-1);
    pub const MEDIAN: Self = Self(0);
    pub const MEAN_ENERGY: Self = Self(1);
    pub const MEAN_SONES: Self = Self(2);
    pub const MEAN_DB: Self = Self(3);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 3 => "mean dB", 2 => "mean sones", 1 => "mean energy", 0 => "median", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "median") { return Self::MEDIAN; } if same(s, "mean energy") { return Self::MEAN_ENERGY; } if same(s, "mean sones") { return Self::MEAN_SONES; } if same(s, "mean dB") { return Self::MEAN_DB; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/SoundAnalysisArea_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundAnalysisArea_formant_analysisMethod(pub i32);
impl kSoundAnalysisArea_formant_analysisMethod {
    pub const UNDEFINED: Self = Self(-1);
    pub const BURG: Self = Self(1);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 1 => "Burg", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Burg") { return Self::BURG; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/SoundArea_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundArea_scalingStrategy(pub i32);
impl kSoundArea_scalingStrategy {
    pub const UNDEFINED: Self = Self(-1);
    pub const BY_WHOLE: Self = Self(1);
    pub const BY_WINDOW: Self = Self(2);
    pub const BY_WINDOW_AND_CHANNEL: Self = Self(3);
    pub const FIXED_HEIGHT: Self = Self(4);
    pub const FIXED_RANGE: Self = Self(5);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(5);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 5 => "fixed range", 4 => "fixed height", 3 => "by window and channel", 2 => "by window", 1 => "by whole", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "by whole") { return Self::BY_WHOLE; } if same(s, "by window") { return Self::BY_WINDOW; } if same(s, "by window and channel") { return Self::BY_WINDOW_AND_CHANNEL; } if same(s, "fixed height") { return Self::FIXED_HEIGHT; } if same(s, "fixed range") { return Self::FIXED_RANGE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/SoundRecorder_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundRecorder_meter(pub i32);
impl kSoundRecorder_meter {
    pub const UNDEFINED: Self = Self(-1);
    pub const INTENSITY: Self = Self(1);
    pub const CENTRE_OF_GRAVITY_VERSUS_INTENSITY: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "centre of gravity ~ intensity", 1 => "intensity", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "intensity") { return Self::INTENSITY; } if same(s, "centre of gravity ~ intensity") { return Self::CENTRE_OF_GRAVITY_VERSUS_INTENSITY; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// foned/TextGridArea_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kTextGridArea_showNumberOf(pub i32);
impl kTextGridArea_showNumberOf {
    pub const UNDEFINED: Self = Self(-1);
    pub const NOTHING: Self = Self(1);
    pub const INTERVALS_OR_POINTS: Self = Self(2);
    pub const NONEMPTY_INTERVALS_OR_POINTS: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 3 => "non-empty intervals or points", 2 => "intervals or points", 1 => "nothing", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "nothing") { return Self::NOTHING; } if same(s, "intervals or points") { return Self::INTERVALS_OR_POINTS; } if same(s, "non-empty intervals or points") { return Self::NONEMPTY_INTERVALS_OR_POINTS; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/DataModeler_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kDataModelerData(pub i32);
impl kDataModelerData {
    pub const UNDEFINED: Self = Self(-1);
    pub const VALID: Self = Self(1);
    pub const INVALID: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Invalid", 1 => "Valid", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Valid") { return Self::VALID; } if same(s, "Invalid") { return Self::INVALID; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/DataModeler_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kDataModelerFunction(pub i32);
impl kDataModelerFunction {
    pub const UNDEFINED: Self = Self(-1);
    pub const LINEAR: Self = Self(1);
    pub const POLYNOME: Self = Self(2);
    pub const LEGENDRE: Self = Self(3);
    pub const SIGMOID: Self = Self(4);
    pub const SIGMOID_PLUS_CONSTANT: Self = Self(5);
    pub const EXPONENTIAL: Self = Self(6);
    pub const EXPONENTIAL_PLUS_CONSTANT: Self = Self(7);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(7);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 7 => "Exponential plus constant", 6 => "Exponential", 5 => "Sigmoid plus constant", 4 => "Sigmoid", 3 => "Legendre polynomials", 2 => "Standard polynomials", 1 => "Linear terms", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Linear terms") { return Self::LINEAR; } if same(s, "Standard polynomials") { return Self::POLYNOME; } if same(s, "Legendre polynomials") { return Self::LEGENDRE; } if same(s, "Sigmoid") { return Self::SIGMOID; } if same(s, "Sigmoid plus constant") { return Self::SIGMOID_PLUS_CONSTANT; } if same(s, "Exponential") { return Self::EXPONENTIAL; } if same(s, "Exponential plus constant") { return Self::EXPONENTIAL_PLUS_CONSTANT; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/DataModeler_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kDataModelerParameterStatus(pub i32);
impl kDataModelerParameterStatus {
    pub const UNDEFINED: Self = Self(-1);
    pub const FREE: Self = Self(1);
    pub const FIXED_: Self = Self(2);
    pub const FIXED_EXTRA: Self = Self(3);
    pub const NOT_DEFINED: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(4);
    pub fn text(self) -> &'static str { match self.0 { 4 => "Undefined", 3 => "Fixed extra", 2 => "Fixed", 1 => "Free", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Free") { return Self::FREE; } if same(s, "Fixed") { return Self::FIXED_; } if same(s, "Fixed extra") { return Self::FIXED_EXTRA; } if same(s, "Undefined") { return Self::NOT_DEFINED; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/DataModeler_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kDataModelerWeights(pub i32);
impl kDataModelerWeights {
    pub const UNDEFINED: Self = Self(-1);
    pub const EQUAL_WEIGHTS: Self = Self(1);
    pub const ONE_OVER_SIGMA: Self = Self(2);
    pub const ONE_OVER_SQRTSIGMA: Self = Self(3);
    pub const RELATIVE_: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(4);
    pub fn text(self) -> &'static str { match self.0 { 4 => "Relative", 3 => "One over sqrt(sigma)", 2 => "One over sigma", 1 => "Equal", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Equal") { return Self::EQUAL_WEIGHTS; } if same(s, "One over sigma") { return Self::ONE_OVER_SIGMA; } if same(s, "One over sqrt(sigma)") { return Self::ONE_OVER_SQRTSIGMA; } if same(s, "Relative") { return Self::RELATIVE_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/DataModeler_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kDataModelerShrinkage(pub i32);
impl kDataModelerShrinkage {
    pub const UNDEFINED: Self = Self(-1);
    pub const NONE: Self = Self(0);
    pub const RIDGE_REGRESSION: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 1 => "Ridge regression", 0 => "None", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "None") { return Self::NONE; } if same(s, "Ridge regression") { return Self::RIDGE_REGRESSION; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/GaussianMixture_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGaussianMixtureStorage(pub i32);
impl kGaussianMixtureStorage {
    pub const UNDEFINED: Self = Self(-1);
    pub const COMPLETE: Self = Self(1);
    pub const DIAGONALS: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Diagonals", 1 => "Complete", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Complete") { return Self::COMPLETE; } if same(s, "Diagonals") { return Self::DIAGONALS; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/GaussianMixture_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kGaussianMixtureCriterion(pub i32);
impl kGaussianMixtureCriterion {
    pub const UNDEFINED: Self = Self(-1);
    pub const LIKELIHOOD: Self = Self(1);
    pub const MESSAGE_LENGTH: Self = Self(2);
    pub const BAYES_INFORMATION: Self = Self(3);
    pub const AKAIKE_INFORMATION: Self = Self(4);
    pub const AKAIKE_CORRECTED: Self = Self(5);
    pub const COMPLETE_DATA_ML: Self = Self(6);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(6);
    pub const DEFAULT: Self = Self(6);
    pub fn text(self) -> &'static str { match self.0 { 6 => "Complete-data ML", 5 => "Akaike corrected", 4 => "Akaike information", 3 => "Bayes information", 2 => "Message length", 1 => "Likelihood", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Likelihood") { return Self::LIKELIHOOD; } if same(s, "Message length") { return Self::MESSAGE_LENGTH; } if same(s, "Bayes information") { return Self::BAYES_INFORMATION; } if same(s, "Akaike information") { return Self::AKAIKE_INFORMATION; } if same(s, "Akaike corrected") { return Self::AKAIKE_CORRECTED; } if same(s, "Complete-data ML") { return Self::COMPLETE_DATA_ML; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/HMM_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kHMMstorage(pub i32);
impl kHMMstorage {
    pub const UNDEFINED: Self = Self(-1);
    pub const COMPLETE: Self = Self(1);
    pub const DIAGONALS: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Diagonals", 1 => "Complete", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Complete") { return Self::COMPLETE; } if same(s, "Diagonals") { return Self::DIAGONALS; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/KlattGrid_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kKlattGridFormantType(pub i32);
impl kKlattGridFormantType {
    pub const UNDEFINED: Self = Self(-1);
    pub const ORAL: Self = Self(1);
    pub const NASAL: Self = Self(2);
    pub const FRICATION: Self = Self(3);
    pub const TRACHEAL: Self = Self(4);
    pub const NASAL_ANTI: Self = Self(5);
    pub const TRACHEAL_ANTI: Self = Self(6);
    pub const DELTA: Self = Self(7);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(7);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 7 => "Delta formant", 6 => "Tracheal antiformant", 5 => "Nasal antiformant", 4 => "Tracheal formant", 3 => "Frication formant", 2 => "Nasal formant", 1 => "Oral formant", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Oral formant") { return Self::ORAL; } if same(s, "Nasal formant") { return Self::NASAL; } if same(s, "Frication formant") { return Self::FRICATION; } if same(s, "Frication Formant") { return Self::FRICATION; } if same(s, "Tracheal formant") { return Self::TRACHEAL; } if same(s, "Nasal antiformant") { return Self::NASAL_ANTI; } if same(s, "Nasal Antiformant") { return Self::NASAL_ANTI; } if same(s, "Tracheal antiformant") { return Self::TRACHEAL_ANTI; } if same(s, "Delta formant") { return Self::DELTA; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/KlattGrid_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kKlattGridFilterModel(pub i32);
impl kKlattGridFilterModel {
    pub const UNDEFINED: Self = Self(-1);
    pub const CASCADE: Self = Self(1);
    pub const PARALLEL: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Parallel", 1 => "Cascade", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Cascade") { return Self::CASCADE; } if same(s, "Parallel") { return Self::PARALLEL; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/MDS_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMDS_AnalysisScale(pub i32);
impl kMDS_AnalysisScale {
    pub const UNDEFINED: Self = Self(-1);
    pub const ABSOLUTE_: Self = Self(0);
    pub const RATIO: Self = Self(1);
    pub const INTERVAL: Self = Self(2);
    pub const SPLINE: Self = Self(3);
    pub const ORDINAL: Self = Self(4);
    pub const NOMINAL: Self = Self(5);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(5);
    pub const DEFAULT: Self = Self(5);
    pub fn text(self) -> &'static str { match self.0 { 5 => "Nominal", 4 => "Ordinal", 3 => "Spline", 2 => "Interval", 1 => "Ratio", 0 => "Absolute", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Absolute") { return Self::ABSOLUTE_; } if same(s, "Ratio") { return Self::RATIO; } if same(s, "Interval") { return Self::INTERVAL; } if same(s, "Spline") { return Self::SPLINE; } if same(s, "Ordinal") { return Self::ORDINAL; } if same(s, "Nominal") { return Self::NOMINAL; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/MDS_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMDS_TiesHandling(pub i32);
impl kMDS_TiesHandling {
    pub const UNDEFINED: Self = Self(-1);
    pub const NONE: Self = Self(0);
    pub const PRIMARY_APPROACH: Self = Self(1);
    pub const SECONDARY_APPROACH: Self = Self(2);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Secondary approach", 1 => "Primary approach", 0 => "None", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "None") { return Self::NONE; } if same(s, "Primary approach") { return Self::PRIMARY_APPROACH; } if same(s, "Secondary approach") { return Self::SECONDARY_APPROACH; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/MDS_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMDS_stressMeasure(pub i32);
impl kMDS_stressMeasure {
    pub const UNDEFINED: Self = Self(-1);
    pub const NORMALIZED: Self = Self(1);
    pub const KRUSKAL_1: Self = Self(2);
    pub const KRUSKAL_2: Self = Self(3);
    pub const RAW: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 4 => "Raw", 3 => "Kruskal's stress-2", 2 => "Kruskal's stress-1", 1 => "Normalized", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Normalized") { return Self::NORMALIZED; } if same(s, "Kruskal's stress-1") { return Self::KRUSKAL_1; } if same(s, "Kruskal's stress-2") { return Self::KRUSKAL_2; } if same(s, "Raw") { return Self::RAW; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/MDS_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMDS_KruskalStress(pub i32);
impl kMDS_KruskalStress {
    pub const UNDEFINED: Self = Self(-1);
    pub const KRUSKAL_1: Self = Self(2);
    pub const KRUSKAL_2: Self = Self(3);
    pub const MIN: Self = Self(2);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 3 => "Kruskal's stress-2", 2 => "Kruskal's stress-1", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Kruskal's stress-1") { return Self::KRUSKAL_1; } if same(s, "Kruskal's stress-2") { return Self::KRUSKAL_2; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/MDS_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMDS_splineType(pub i32);
impl kMDS_splineType {
    pub const UNDEFINED: Self = Self(-1);
    pub const M_SPLINE: Self = Self(1);
    pub const I_SPLINE: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "I-spline", 1 => "M-spline", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "M-spline") { return Self::M_SPLINE; } if same(s, "I-spline") { return Self::I_SPLINE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/NavigationContext_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kContext_combination(pub i32);
impl kContext_combination {
    pub const UNDEFINED: Self = Self(-1);
    pub const BEFORE: Self = Self(1);
    pub const AFTER: Self = Self(2);
    pub const BEFORE_AND_AFTER: Self = Self(3);
    pub const BEFORE_OR_AFTER_NOT_BOTH: Self = Self(4);
    pub const BEFORE_OR_AFTER_OR_BOTH: Self = Self(5);
    pub const NO_BEFORE_AND_NO_AFTER: Self = Self(6);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(6);
    pub const DEFAULT: Self = Self(6);
    pub fn text(self) -> &'static str { match self.0 { 6 => "no before and no after", 5 => "before or after or both", 4 => "before or after, not both", 3 => "before and after", 2 => "after", 1 => "before", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "before") { return Self::BEFORE; } if same(s, "after") { return Self::AFTER; } if same(s, "before and after") { return Self::BEFORE_AND_AFTER; } if same(s, "before or after, not both") { return Self::BEFORE_OR_AFTER_NOT_BOTH; } if same(s, "before or after or both") { return Self::BEFORE_OR_AFTER_OR_BOTH; } if same(s, "no before and no after") { return Self::NO_BEFORE_AND_NO_AFTER; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/NavigationContext_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kContext_where(pub i32);
impl kContext_where {
    pub const UNDEFINED: Self = Self(-1);
    pub const TOPIC: Self = Self(1);
    pub const BEFORE: Self = Self(2);
    pub const AFTER: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 3 => "after", 2 => "before", 1 => "topic", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "topic") { return Self::TOPIC; } if same(s, "before") { return Self::BEFORE; } if same(s, "after") { return Self::AFTER; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/NavigationContext_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMatchBoolean(pub i32);
impl kMatchBoolean {
    pub const UNDEFINED: Self = Self(-1);
    pub const AND_: Self = Self(1);
    pub const OR_: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "OR", 1 => "AND", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "AND") { return Self::AND_; } if same(s, "OR") { return Self::OR_; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/Sound_extensions_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundDrawingDirection(pub i32);
impl kSoundDrawingDirection {
    pub const UNDEFINED: Self = Self(-1);
    pub const LEFT_TO_RIGHT: Self = Self(1);
    pub const RIGHT_TO_LEFT: Self = Self(2);
    pub const BOTTOM_TO_TOP: Self = Self(3);
    pub const TOP_TO_BOTTOM: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 4 => "top-to-bottom", 3 => "bottom-to-top", 2 => "right-to-left", 1 => "left-to-right", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "left-to-right") { return Self::LEFT_TO_RIGHT; } if same(s, "right-to-left") { return Self::RIGHT_TO_LEFT; } if same(s, "bottom-to-top") { return Self::BOTTOM_TO_TOP; } if same(s, "top-to-bottom") { return Self::TOP_TO_BOTTOM; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/Sound_extensions_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundNoiseReductionMethod(pub i32);
impl kSoundNoiseReductionMethod {
    pub const UNDEFINED: Self = Self(-1);
    pub const SPECTRAL_SUBTRACTION: Self = Self(1);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 1 => "spectral-subtraction", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "spectral-subtraction") { return Self::SPECTRAL_SUBTRACTION; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/Sound_extensions_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSoundToMP3Encoding(pub i32);
impl kSoundToMP3Encoding {
    pub const UNDEFINED: Self = Self(-1);
    pub const ABR: Self = Self(1);
    pub const CBR: Self = Self(2);
    pub const VBR: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 3 => "Variable bit rate", 2 => "Constant bit rate", 1 => "Average bit rate", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Average bit rate") { return Self::ABR; } if same(s, "Constant bit rate") { return Self::CBR; } if same(s, "Variable bit rate") { return Self::VBR; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/SSCP_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSSCPstorage(pub i32);
impl kSSCPstorage {
    pub const UNDEFINED: Self = Self(-1);
    pub const COMPLETE: Self = Self(1);
    pub const DIAGONAL: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Diagonal", 1 => "Complete", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Complete") { return Self::COMPLETE; } if same(s, "Diagonal") { return Self::DIAGONAL; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/TextGridTierNavigator_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMatchDomain(pub i32);
impl kMatchDomain {
    pub const UNDEFINED: Self = Self(-1);
    pub const TOPIC_START_TO_TOPIC_END: Self = Self(1);
    pub const MATCH_START_TO_MATCH_END: Self = Self(2);
    pub const BEFORE_START_TO_TOPIC_END: Self = Self(3);
    pub const BEFORE_START_TO_AFTER_END: Self = Self(4);
    pub const TOPIC_START_TO_AFTER_END: Self = Self(5);
    pub const BEFORE_START_TO_BEFORE_END: Self = Self(6);
    pub const AFTER_START_TO_AFTER_END: Self = Self(7);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(7);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 7 => "After start to After end", 6 => "Before start to Before end", 5 => "Topic start to After end", 4 => "Before start to After end", 3 => "Before start to Topic end", 2 => "Match start to Match end", 1 => "Topic start to Topic end", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Topic start to Topic end") { return Self::TOPIC_START_TO_TOPIC_END; } if same(s, "Match start to Match end") { return Self::MATCH_START_TO_MATCH_END; } if same(s, "Before start to Topic end") { return Self::BEFORE_START_TO_TOPIC_END; } if same(s, "Before start to After end") { return Self::BEFORE_START_TO_AFTER_END; } if same(s, "Topic start to After end") { return Self::TOPIC_START_TO_AFTER_END; } if same(s, "Before start to Before end") { return Self::BEFORE_START_TO_BEFORE_END; } if same(s, "After start to After end") { return Self::AFTER_START_TO_AFTER_END; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/TextGridTierNavigator_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kMatchDomainAlignment(pub i32);
impl kMatchDomainAlignment {
    pub const UNDEFINED: Self = Self(-1);
    pub const IS_BEFORE: Self = Self(1);
    pub const TOUCHES_BEFORE: Self = Self(2);
    pub const OVERLAPS_BEFORE: Self = Self(3);
    pub const IS_INSIDE: Self = Self(4);
    pub const OVERLAPS_AFTER: Self = Self(5);
    pub const TOUCHES_AFTER: Self = Self(6);
    pub const IS_AFTER: Self = Self(7);
    pub const OVERLAPS_BEFORE_AND_AFTER: Self = Self(8);
    pub const TOUCHES_BEFORE_AND_AFTER: Self = Self(9);
    pub const IS_OUTSIDE: Self = Self(10);
    pub const IS_ANYWHERE: Self = Self(11);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(11);
    pub const DEFAULT: Self = Self(8);
    pub fn text(self) -> &'static str { match self.0 { 11 => "is anywhere", 10 => "is outside", 9 => "touches before and after", 8 => "overlaps before and after", 7 => "is after", 6 => "touches after", 5 => "overlaps after", 4 => "is inside", 3 => "overlaps before", 2 => "touches before", 1 => "is before", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "is before") { return Self::IS_BEFORE; } if same(s, "touches before") { return Self::TOUCHES_BEFORE; } if same(s, "overlaps before") { return Self::OVERLAPS_BEFORE; } if same(s, "is inside") { return Self::IS_INSIDE; } if same(s, "overlaps after") { return Self::OVERLAPS_AFTER; } if same(s, "touches after") { return Self::TOUCHES_AFTER; } if same(s, "is after") { return Self::IS_AFTER; } if same(s, "overlaps before and after") { return Self::OVERLAPS_BEFORE_AND_AFTER; } if same(s, "touches before and after") { return Self::TOUCHES_BEFORE_AND_AFTER; } if same(s, "is outside") { return Self::IS_OUTSIDE; } if same(s, "is anywhere") { return Self::IS_ANYWHERE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/Vector_extensions_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kVectorSearchDirection(pub i32);
impl kVectorSearchDirection {
    pub const UNDEFINED: Self = Self(-1);
    pub const LEFT: Self = Self(1);
    pub const RIGHT: Self = Self(2);
    pub const NEAREST: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 3 => "nearest", 2 => "right", 1 => "left", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "left") { return Self::LEFT; } if same(s, "right") { return Self::RIGHT; } if same(s, "nearest") { return Self::NEAREST; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/VowelEditor_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kVowelEditor_speakerType(pub i32);
impl kVowelEditor_speakerType {
    pub const UNDEFINED: Self = Self(-1);
    pub const MAN: Self = Self(0);
    pub const WOMAN: Self = Self(1);
    pub const CHILD: Self = Self(2);
    pub const UNKNOWN: Self = Self(3);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 3 => "unknown", 2 => "child", 1 => "woman", 0 => "man", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "man") { return Self::MAN; } if same(s, "woman") { return Self::WOMAN; } if same(s, "child") { return Self::CHILD; } if same(s, "unknown") { return Self::UNKNOWN; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/VowelEditor_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kVowelEditor_marksDataSet(pub i32);
impl kVowelEditor_marksDataSet {
    pub const UNDEFINED: Self = Self(-1);
    pub const AMERICAN_ENGLISH: Self = Self(1);
    pub const DUTCH: Self = Self(2);
    pub const NONE: Self = Self(3);
    pub const OTHER: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(4);
    pub fn text(self) -> &'static str { match self.0 { 4 => "other", 3 => "none", 2 => "Dutch", 1 => "American English", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "American English") { return Self::AMERICAN_ENGLISH; } if same(s, "Dutch") { return Self::DUTCH; } if same(s, "none") { return Self::NONE; } if same(s, "other") { return Self::OTHER; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// dwtools/VowelEditor_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kVowelEditor_frequencyScale(pub i32);
impl kVowelEditor_frequencyScale {
    pub const UNDEFINED: Self = Self(-1);
    pub const LOGARITHMIC: Self = Self(1);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 1 => "logarithmic", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "logarithmic") { return Self::LOGARITHMIC; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/Cepstrum_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kCepstrum_peakInterpolation(pub i32);
impl kCepstrum_peakInterpolation {
    pub const UNDEFINED: Self = Self(-1);
    pub const NONE: Self = Self(0);
    pub const PARABOLIC: Self = Self(1);
    pub const CUBIC: Self = Self(2);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "cubic", 1 => "parabolic", 0 => "none", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "none") { return Self::NONE; } if same(s, "parabolic") { return Self::PARABOLIC; } if same(s, "cubic") { return Self::CUBIC; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/Cepstrum_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kCepstrum_trendType(pub i32);
impl kCepstrum_trendType {
    pub const UNDEFINED: Self = Self(-1);
    pub const LINEAR: Self = Self(1);
    pub const EXPONENTIAL_DECAY: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Exponential decay", 1 => "Straight", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Straight") { return Self::LINEAR; } if same(s, "Exponential decay") { return Self::EXPONENTIAL_DECAY; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/Cepstrum_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kCepstrum_trendFit(pub i32);
impl kCepstrum_trendFit {
    pub const UNDEFINED: Self = Self(-1);
    pub const ROBUST_THEIL_INCOMPLETE: Self = Self(1);
    pub const LEAST_SQUARES: Self = Self(2);
    pub const ROBUST_THEIL_COMPLETE: Self = Self(3);
    pub const ROBUST_SIEGEL: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 4 => "Robust (Siegel)", 3 => "Robust slow", 2 => "Least squares", 1 => "Robust", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Robust") { return Self::ROBUST_THEIL_INCOMPLETE; } if same(s, "Least squares") { return Self::LEAST_SQUARES; } if same(s, "Robust slow") { return Self::ROBUST_THEIL_COMPLETE; } if same(s, "Robust (Siegel)") { return Self::ROBUST_SIEGEL; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/Cepstrum_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kCepstrum_CPPcompatibility(pub i32);
impl kCepstrum_CPPcompatibility {
    pub const UNDEFINED: Self = Self(-1);
    pub const CURRENT: Self = Self(1);
    pub const PRAAT_6_0_48: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "6.0.48", 1 => "current", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "current") { return Self::CURRENT; } if same(s, "6.0.48") { return Self::PRAAT_6_0_48; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/Formant_extensions_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kSlopeCurve(pub i32);
impl kSlopeCurve {
    pub const UNDEFINED: Self = Self(-1);
    pub const EXPONENTIAL_PLUS_CONSTANT: Self = Self(1);
    pub const PARABOLIC: Self = Self(2);
    pub const SIGMOID_PLUS_CONSTANT: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 3 => "Sigmoid plus constant", 2 => "Parabolic", 1 => "Exponential plus constant", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Exponential plus constant") { return Self::EXPONENTIAL_PLUS_CONSTANT; } if same(s, "Parabolic") { return Self::PARABOLIC; } if same(s, "Sigmoid plus constant") { return Self::SIGMOID_PLUS_CONSTANT; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/FormantModeler_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kFormantModelerTrackShift(pub i32);
impl kFormantModelerTrackShift {
    pub const UNDEFINED: Self = Self(-1);
    pub const NO_: Self = Self(1);
    pub const UP: Self = Self(2);
    pub const DOWN: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 3 => "Down", 2 => "Up", 1 => "No", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "No") { return Self::NO_; } if same(s, "Up") { return Self::UP; } if same(s, "Down") { return Self::DOWN; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/FormantModeler_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kFormantModelerWeights(pub i32);
impl kFormantModelerWeights {
    pub const UNDEFINED: Self = Self(-1);
    pub const EQUAL_WEIGHTS: Self = Self(1);
    pub const ONE_OVER_BANDWIDTH: Self = Self(2);
    pub const ONE_OVER_SQRTBANDWIDTH: Self = Self(3);
    pub const Q_FACTOR: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(4);
    pub fn text(self) -> &'static str { match self.0 { 4 => "Q-factor", 3 => "One over sqrt(bandwidth)", 2 => "One over bandwidth", 1 => "Equal", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Equal") { return Self::EQUAL_WEIGHTS; } if same(s, "One over bandwidth") { return Self::ONE_OVER_BANDWIDTH; } if same(s, "One over sqrt(bandwidth)") { return Self::ONE_OVER_SQRTBANDWIDTH; } if same(s, "Q-factor") { return Self::Q_FACTOR; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// LPC/LPC_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kLPC_Analysis(pub i32);
impl kLPC_Analysis {
    pub const UNDEFINED: Self = Self(-1);
    pub const AUTOCORRELATION: Self = Self(1);
    pub const COVARIANCE: Self = Self(2);
    pub const BURG: Self = Self(3);
    pub const MARPLE: Self = Self(4);
    pub const ROBUST: Self = Self(5);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(5);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 5 => "Robust", 4 => "Marple", 3 => "Burg", 2 => "Covariance", 1 => "Autocorrelation", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Autocorrelation") { return Self::AUTOCORRELATION; } if same(s, "Covariance") { return Self::COVARIANCE; } if same(s, "Burg") { return Self::BURG; } if same(s, "Marple") { return Self::MARPLE; } if same(s, "Robust") { return Self::ROBUST; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/Layer_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kLayer_activationType(pub i32);
impl kLayer_activationType {
    pub const UNDEFINED: Self = Self(-1);
    pub const DETERMINISTIC: Self = Self(0);
    pub const STOCHASTIC: Self = Self(1);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(1);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 1 => "stochastic", 0 => "deterministic", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "deterministic") { return Self::DETERMINISTIC; } if same(s, "stochastic") { return Self::STOCHASTIC; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/Network_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kNetwork_activityClippingRule(pub i32);
impl kNetwork_activityClippingRule {
    pub const UNDEFINED: Self = Self(-1);
    pub const SIGMOID: Self = Self(0);
    pub const LINEAR: Self = Self(1);
    pub const TOP_SIGMOID: Self = Self(2);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "top-sigmoid", 1 => "linear", 0 => "sigmoid", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "sigmoid") { return Self::SIGMOID; } if same(s, "linear") { return Self::LINEAR; } if same(s, "top-sigmoid") { return Self::TOP_SIGMOID; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/NoulliGridEditor_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kNoulliGridEditor_showCategoryInSelectionViewerAs(pub i32);
impl kNoulliGridEditor_showCategoryInSelectionViewerAs {
    pub const UNDEFINED: Self = Self(-1);
    pub const COLOUR: Self = Self(1);
    pub const COLOUR_AND_TEXT: Self = Self(2);
    pub const PICTURE: Self = Self(3);
    pub const PICTURE_AND_TEXT: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 4 => "picture and text", 3 => "picture", 2 => "colour and text", 1 => "colour", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "colour") { return Self::COLOUR; } if same(s, "colour and text") { return Self::COLOUR_AND_TEXT; } if same(s, "picture") { return Self::PICTURE; } if same(s, "picture and text") { return Self::PICTURE_AND_TEXT; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/OTGrammar_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kOTGrammar_decisionStrategy(pub i32);
impl kOTGrammar_decisionStrategy {
    pub const UNDEFINED: Self = Self(-1);
    pub const OPTIMALITY_THEORY: Self = Self(0);
    pub const HARMONIC_GRAMMAR: Self = Self(1);
    pub const LINEAR_OT: Self = Self(2);
    pub const EXPONENTIAL_HG: Self = Self(3);
    pub const MAXIMUM_ENTROPY: Self = Self(4);
    pub const POSITIVE_HG: Self = Self(5);
    pub const EXPONENTIAL_MAXIMUM_ENTROPY: Self = Self(6);
    pub const NONNEGATIVE_MAXIMUM_ENTROPY: Self = Self(7);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(7);
    pub const DEFAULT: Self = Self(0);
    pub fn text(self) -> &'static str { match self.0 { 7 => "NonNegativeMaximumEntropy", 6 => "ExponentialMaximumEntropy", 5 => "PositiveHG", 4 => "MaximumEntropy", 3 => "ExponentialHG", 2 => "LinearOT", 1 => "HarmonicGrammar", 0 => "OptimalityTheory", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "OptimalityTheory") { return Self::OPTIMALITY_THEORY; } if same(s, "HarmonicGrammar") { return Self::HARMONIC_GRAMMAR; } if same(s, "LinearOT") { return Self::LINEAR_OT; } if same(s, "ExponentialHG") { return Self::EXPONENTIAL_HG; } if same(s, "MaximumEntropy") { return Self::MAXIMUM_ENTROPY; } if same(s, "PositiveHG") { return Self::POSITIVE_HG; } if same(s, "ExponentialMaximumEntropy") { return Self::EXPONENTIAL_MAXIMUM_ENTROPY; } if same(s, "NonNegativeMaximumEntropy") { return Self::NONNEGATIVE_MAXIMUM_ENTROPY; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/OTGrammar_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kOTGrammar_rerankingStrategy(pub i32);
impl kOTGrammar_rerankingStrategy {
    pub const UNDEFINED: Self = Self(-1);
    pub const DEMOTION_ONLY: Self = Self(0);
    pub const SYMMETRIC_ONE: Self = Self(1);
    pub const SYMMETRIC_ALL: Self = Self(2);
    pub const SYMMETRIC_ALL_SKIPPABLE: Self = Self(3);
    pub const WEIGHTED_UNCANCELLED: Self = Self(4);
    pub const WEIGHTED_ALL: Self = Self(5);
    pub const EDCD: Self = Self(6);
    pub const EDCD_WITH_VACATION: Self = Self(7);
    pub const WEIGHTED_ALL_UP_HIGHEST_DOWN: Self = Self(8);
    pub const WEIGHTED_ALL_UP_HIGHEST_DOWN_2012: Self = Self(9);
    pub const WEIGHTED_ALL_UP_HIGH_DOWN: Self = Self(10);
    pub const WEIGHTED_ALL_UP_HIGH_DOWN_2012: Self = Self(11);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(11);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 11 => "Weighted all up, high down (2012)", 10 => "Weighted all up, high down", 9 => "Weighted all up, highest down (2012)", 8 => "Weighted all up, highest down", 7 => "EDCD with vacation", 6 => "EDCD", 5 => "Weighted all", 4 => "Weighted uncancelled", 3 => "Symmetric all (skippable)", 2 => "Symmetric all", 1 => "Symmetric one", 0 => "Demotion only", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Demotion only") { return Self::DEMOTION_ONLY; } if same(s, "Symmetric one") { return Self::SYMMETRIC_ONE; } if same(s, "Symmetric all") { return Self::SYMMETRIC_ALL; } if same(s, "Symmetric all (skippable)") { return Self::SYMMETRIC_ALL_SKIPPABLE; } if same(s, "Weighted uncancelled") { return Self::WEIGHTED_UNCANCELLED; } if same(s, "Weighted all") { return Self::WEIGHTED_ALL; } if same(s, "EDCD") { return Self::EDCD; } if same(s, "EDCD with vacation") { return Self::EDCD_WITH_VACATION; } if same(s, "Weighted all up, highest down") { return Self::WEIGHTED_ALL_UP_HIGHEST_DOWN; } if same(s, "Weighted all up, highest down (2012)") { return Self::WEIGHTED_ALL_UP_HIGHEST_DOWN_2012; } if same(s, "Weighted all up, high down") { return Self::WEIGHTED_ALL_UP_HIGH_DOWN; } if same(s, "Weighted all up, high down (2012)") { return Self::WEIGHTED_ALL_UP_HIGH_DOWN_2012; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/OTGrammar_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kOTGrammar_createTongueRootGrammar_constraintSet(pub i32);
impl kOTGrammar_createTongueRootGrammar_constraintSet {
    pub const UNDEFINED: Self = Self(-1);
    pub const FIVE: Self = Self(1);
    pub const NINE: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Nine", 1 => "Five", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Five") { return Self::FIVE; } if same(s, "Nine") { return Self::NINE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/OTGrammar_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kOTGrammar_createTongueRootGrammar_ranking(pub i32);
impl kOTGrammar_createTongueRootGrammar_ranking {
    pub const UNDEFINED: Self = Self(-1);
    pub const EQUAL: Self = Self(1);
    pub const RANDOM: Self = Self(2);
    pub const INFANT: Self = Self(3);
    pub const WOLOF: Self = Self(4);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(4);
    pub const DEFAULT: Self = Self(3);
    pub fn text(self) -> &'static str { match self.0 { 4 => "Wolof", 3 => "infant", 2 => "random", 1 => "equal", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "equal") { return Self::EQUAL; } if same(s, "random") { return Self::RANDOM; } if same(s, "infant") { return Self::INFANT; } if same(s, "Wolof") { return Self::WOLOF; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// gram/OTGrammar_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kOTGrammar_createMetricsGrammar_initialRanking(pub i32);
impl kOTGrammar_createMetricsGrammar_initialRanking {
    pub const UNDEFINED: Self = Self(-1);
    pub const EQUAL: Self = Self(1);
    pub const FOOT_FORM_HIGH: Self = Self(2);
    pub const WSP_HIGH: Self = Self(3);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(3);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 3 => "WSP high", 2 => "foot form high", 1 => "equal", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "equal") { return Self::EQUAL; } if same(s, "foot form high") { return Self::FOOT_FORM_HIGH; } if same(s, "WSP high") { return Self::WSP_HIGH; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// artsynth/Articulation_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kArt_muscle(pub i32);
impl kArt_muscle {
    pub const UNDEFINED: Self = Self(-1);
    pub const NONE_: Self = Self(0);
    pub const LUNGS: Self = Self(1);
    pub const INTERARYTENOID: Self = Self(2);
    pub const CRICOTHYROID: Self = Self(3);
    pub const VOCALIS: Self = Self(4);
    pub const THYROARYTENOID: Self = Self(5);
    pub const POSTERIOR_CRICOARYTENOID: Self = Self(6);
    pub const LATERAL_CRICOARYTENOID: Self = Self(7);
    pub const STYLOHYOID: Self = Self(8);
    pub const STERNOHYOID: Self = Self(9);
    pub const THYROPHARYNGEUS: Self = Self(10);
    pub const LOWER_CONSTRICTOR: Self = Self(11);
    pub const MIDDLE_CONSTRICTOR: Self = Self(12);
    pub const UPPER_CONSTRICTOR: Self = Self(13);
    pub const SPHINCTER: Self = Self(14);
    pub const HYOGLOSSUS: Self = Self(15);
    pub const STYLOGLOSSUS: Self = Self(16);
    pub const GENIOGLOSSUS: Self = Self(17);
    pub const UPPER_TONGUE: Self = Self(18);
    pub const LOWER_TONGUE: Self = Self(19);
    pub const TRANSVERSE_TONGUE: Self = Self(20);
    pub const VERTICAL_TONGUE: Self = Self(21);
    pub const RISORIUS: Self = Self(22);
    pub const ORBICULARIS_ORIS: Self = Self(23);
    pub const LEVATOR_PALATINI: Self = Self(24);
    pub const TENSOR_PALATINI: Self = Self(25);
    pub const MASSETER: Self = Self(26);
    pub const MYLOHYOID: Self = Self(27);
    pub const LATERAL_PTERYGOID: Self = Self(28);
    pub const BUCCINATOR: Self = Self(29);
    pub const MIN: Self = Self(0);
    pub const MAX: Self = Self(29);
    pub const DEFAULT: Self = Self(1);
    pub fn text(self) -> &'static str { match self.0 { 29 => "Buccinator", 28 => "LateralPterygoid", 27 => "Mylohyoid", 26 => "Masseter", 25 => "TensorPalatini", 24 => "LevatorPalatini", 23 => "OrbicularisOris", 22 => "Risorius", 21 => "VerticalTongue", 20 => "TransverseTongue", 19 => "LowerTongue", 18 => "UpperTongue", 17 => "Genioglossus", 16 => "Styloglossus", 15 => "Hyoglossus", 14 => "Sphincter", 13 => "UpperConstrictor", 12 => "MiddleConstrictor", 11 => "LowerConstrictor", 10 => "Thyropharyngeus", 9 => "Sternohyoid", 8 => "Stylohyoid", 7 => "LateralCricoarytenoid", 6 => "PosteriorCricoarytenoid", 5 => "Thyroarytenoid", 4 => "Vocalis", 3 => "Cricothyroid", 2 => "Interarytenoid", 1 => "Lungs", 0 => "_", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "_") { return Self::NONE_; } if same(s, "Lungs") { return Self::LUNGS; } if same(s, "Interarytenoid") { return Self::INTERARYTENOID; } if same(s, "Cricothyroid") { return Self::CRICOTHYROID; } if same(s, "Vocalis") { return Self::VOCALIS; } if same(s, "Thyroarytenoid") { return Self::THYROARYTENOID; } if same(s, "PosteriorCricoarytenoid") { return Self::POSTERIOR_CRICOARYTENOID; } if same(s, "LateralCricoarytenoid") { return Self::LATERAL_CRICOARYTENOID; } if same(s, "Stylohyoid") { return Self::STYLOHYOID; } if same(s, "Sternohyoid") { return Self::STERNOHYOID; } if same(s, "Thyropharyngeus") { return Self::THYROPHARYNGEUS; } if same(s, "LowerConstrictor") { return Self::LOWER_CONSTRICTOR; } if same(s, "MiddleConstrictor") { return Self::MIDDLE_CONSTRICTOR; } if same(s, "UpperConstrictor") { return Self::UPPER_CONSTRICTOR; } if same(s, "Sphincter") { return Self::SPHINCTER; } if same(s, "Hyoglossus") { return Self::HYOGLOSSUS; } if same(s, "Styloglossus") { return Self::STYLOGLOSSUS; } if same(s, "Genioglossus") { return Self::GENIOGLOSSUS; } if same(s, "UpperTongue") { return Self::UPPER_TONGUE; } if same(s, "LowerTongue") { return Self::LOWER_TONGUE; } if same(s, "TransverseTongue") { return Self::TRANSVERSE_TONGUE; } if same(s, "VerticalTongue") { return Self::VERTICAL_TONGUE; } if same(s, "Risorius") { return Self::RISORIUS; } if same(s, "OrbicularisOris") { return Self::ORBICULARIS_ORIS; } if same(s, "LevatorPalatini") { return Self::LEVATOR_PALATINI; } if same(s, "TensorPalatini") { return Self::TENSOR_PALATINI; } if same(s, "Masseter") { return Self::MASSETER; } if same(s, "Mylohyoid") { return Self::MYLOHYOID; } if same(s, "LateralPterygoid") { return Self::LATERAL_PTERYGOID; } if same(s, "Buccinator") { return Self::BUCCINATOR; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sensors/Electroglottogram_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kElectroglottogram_findClosedIntervalMethod(pub i32);
impl kElectroglottogram_findClosedIntervalMethod {
    pub const UNDEFINED: Self = Self(-1);
    pub const PEAKS: Self = Self(1);
    pub const DERIVATIVE: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Derivative", 1 => "Peaks", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Peaks") { return Self::PEAKS; } if same(s, "Derivative") { return Self::DERIVATIVE; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
/// sensors/Electroglottogram_enums.h
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct kElectroglottogram_extract(pub i32);
impl kElectroglottogram_extract {
    pub const UNDEFINED: Self = Self(-1);
    pub const ELECTROGLOTTOGRAM: Self = Self(1);
    pub const SOUND: Self = Self(2);
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(2);
    pub const DEFAULT: Self = Self(2);
    pub fn text(self) -> &'static str { match self.0 { 2 => "Sound", 1 => "Electroglottogram", _ => Self::DEFAULT.text() } }
    pub fn value(s: &str) -> Self { if same(s, "Electroglottogram") { return Self::ELECTROGLOTTOGRAM; } if same(s, "Sound") { return Self::SOUND; } match s { "\t" => Self::DEFAULT, "\n" => Self::MAX, _ => Self::UNDEFINED } }
}
