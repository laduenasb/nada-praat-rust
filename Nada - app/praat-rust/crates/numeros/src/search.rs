// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_search.cpp (Paul Boersma) y los criterios de melder/melder_enums.h.
use crate::kar::*;
use crate::regular_exp::*;
use crate::str32::*;
use praat_melder::R;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum kMelder_number { EQUAL_TO = 1, NOT_EQUAL_TO, LESS_THAN, LESS_THAN_OR_EQUAL_TO, GREATER_THAN, GREATER_THAN_OR_EQUAL_TO }
pub const kMelder_number_textos: [&str; 6] = ["equal to", "not equal to", "less than", "less than or equal to", "greater than", "greater than or equal to"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum kMelder_string {
    EQUAL_TO = 1, NOT_EQUAL_TO, CONTAINS, DOES_NOT_CONTAIN, STARTS_WITH, DOES_NOT_START_WITH, ENDS_WITH, DOES_NOT_END_WITH,
    CONTAINS_WORD, DOES_NOT_CONTAIN_WORD, CONTAINS_WORD_STARTING_WITH, DOES_NOT_CONTAIN_WORD_STARTING_WITH,
    CONTAINS_WORD_ENDING_WITH, DOES_NOT_CONTAIN_WORD_ENDING_WITH, CONTAINS_INK, DOES_NOT_CONTAIN_INK,
    CONTAINS_INK_STARTING_WITH, DOES_NOT_CONTAIN_INK_STARTING_WITH, CONTAINS_INK_ENDING_WITH, DOES_NOT_CONTAIN_INK_ENDING_WITH,
    MATCH_REGEXP,
}
pub const kMelder_string_textos: [&str; 21] = [
    "is equal to", "is not equal to", "contains", "does not contain", "starts with", "does not start with", "ends with", "does not end with",
    "contains a word equal to", "does not contain a word equal to", "contains a word starting with", "does not contain a word starting with",
    "contains a word ending with", "does not contain a word ending with", "contains ink equal to", "does not contain ink equal to",
    "contains ink starting with", "does not contain ink starting with", "contains ink ending with", "does not contain ink ending with",
    "matches (regex)",
];

pub fn Melder_numberMatchesCriterion(value: f64, which: kMelder_number, criterion: f64) -> bool {
    use kMelder_number::*;
    match which {
        EQUAL_TO => value == criterion,
        NOT_EQUAL_TO => value != criterion,
        LESS_THAN => value < criterion,
        LESS_THAN_OR_EQUAL_TO => value <= criterion,
        GREATER_THAN => value > criterion,
        GREATER_THAN_OR_EQUAL_TO => value >= criterion,
    }
}
fn contiene_palabra(string: &str, find: &str, ink: bool, caseSensitive: bool, startFree: bool, endFree: bool) -> bool {
    let s = a32(string);
    let f = a32(find);
    let f = &f[..f.len() - 1];
    if f.is_empty() { return true }
    let igual = |a: u32, b: u32| if caseSensitive { a == b } else { Melder_toLowerCase(a) == Melder_toLowerCase(b) };
    let borde = |k: u32| if ink { Melder_isHorizontalOrVerticalSpace(k) } else { !Melder_isWordCharacter(k) };
    let n = s.len() - 1;
    (0..n).any(|i| {
        i + f.len() <= n && f.iter().zip(&s[i..]).all(|(a, b)| igual(*a, *b))
            && (startFree || i == 0 || borde(s[i - 1])) && (endFree || i + f.len() == n || borde(s[i + f.len()]))
    })
}
/// Solo falla si el criterio es una expresión regular mal escrita.
pub fn Melder_stringMatchesCriterion(value: &str, which: kMelder_string, criterion: &str, caseSensitive: bool) -> R<bool> {
    use kMelder_string::*;
    let palabra = |ink, startFree, endFree| contiene_palabra(value, criterion, ink, caseSensitive, startFree, endFree);
    Ok(match which {
        EQUAL_TO => str32cmp_optionallyCaseSensitive(value, criterion, caseSensitive) == 0,
        NOT_EQUAL_TO => str32cmp_optionallyCaseSensitive(value, criterion, caseSensitive) != 0,
        CONTAINS => str32str_optionallyCaseSensitive(value, criterion, caseSensitive).is_some(),
        DOES_NOT_CONTAIN => str32str_optionallyCaseSensitive(value, criterion, caseSensitive).is_none(),
        STARTS_WITH => startsWith(value, criterion, caseSensitive),
        DOES_NOT_START_WITH => !startsWith(value, criterion, caseSensitive),
        ENDS_WITH => endsWith(value, criterion, caseSensitive),
        DOES_NOT_END_WITH => !endsWith(value, criterion, caseSensitive),
        CONTAINS_WORD => palabra(false, false, false),
        DOES_NOT_CONTAIN_WORD => !palabra(false, false, false),
        CONTAINS_WORD_STARTING_WITH => palabra(false, false, true),
        DOES_NOT_CONTAIN_WORD_STARTING_WITH => !palabra(false, false, true),
        CONTAINS_WORD_ENDING_WITH => palabra(false, true, false),
        DOES_NOT_CONTAIN_WORD_ENDING_WITH => !palabra(false, true, false),
        CONTAINS_INK => palabra(true, false, false),
        DOES_NOT_CONTAIN_INK => !palabra(true, false, false),
        CONTAINS_INK_STARTING_WITH => palabra(true, false, true),
        DOES_NOT_CONTAIN_INK_STARTING_WITH => !palabra(true, false, true),
        CONTAINS_INK_ENDING_WITH => palabra(true, true, false),
        DOES_NOT_CONTAIN_INK_ENDING_WITH => !palabra(true, true, false),
        MATCH_REGEXP => ExecRE(&mut CompileRE_throwable(criterion, 0)?, value, false),
    })
}
pub fn startsWith(value: &str, criterion: &str, caseSensitive: bool) -> bool {
    str32ncmp_optionallyCaseSensitive(value, criterion, Melder_length(criterion), caseSensitive) == 0
}
pub fn endsWith(value: &str, criterion: &str, caseSensitive: bool) -> bool {
    let sobra = Melder_length(value) - Melder_length(criterion);
    sobra >= 0 && str32cmp_optionallyCaseSensitive(&value.chars().skip(sobra as usize).collect::<String>(), criterion, caseSensitive) == 0
}
/// index_regex y rindex_regex de sys/Formula.cpp: posición desde 1, o 0; el error es el texto de CompileRE.
pub fn index_regex(str: &str, search: &str, backward: bool) -> Result<i64, String> {
    let mut re = CompileRE(search, 0)?;
    Ok(if ExecRE(&mut re, str, backward) { re.startp[0].map_or(0, |i| i as i64 + 1) } else { 0 })
}
