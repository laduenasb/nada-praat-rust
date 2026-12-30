// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TextGridTierNavigator.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
use std::rc::Rc;
fn guarda_grada(x: &dyn Data) -> Option<Rc<dyn Data>> { Some(Rc::from(x.data_copy())) }
pub fn grada(me: &TextGridTierNavigator) -> Rc<dyn Data> { me.tier.clone().expect("grada del navegador") }
/// Tramo o punto `index`: principio, fin y texto.
fn trozo(me: &TextGridTierNavigator, index: i64) -> (f64, f64, String) {
    let g = grada(me);
    let n = TextGridTierNavigator_v_getSize(me);
    if index < 1 || index > n { return (undefined, undefined, "-- undefined --".into()) }
    if let Some(t) = g.as_any().downcast_ref::<IntervalTier>() { let i = &t.intervals.at[u(index)]; return (i.xmin, i.xmax, s(&i.text).into()) }
    let q = &g.as_any().downcast_ref::<TextTier>().expect("TextTier").points.at[u(index)];
    (q.number, q.number, s(&q.mark).into())
}
pub fn TextGridTierNavigator_v_getSize(me: &TextGridTierNavigator) -> i64 {
    let g = grada(me);
    if let Some(t) = g.as_any().downcast_ref::<IntervalTier>() { t.intervals.at.len() as i64 } else { g.as_any().downcast_ref::<TextTier>().expect("TextTier").points.at.len() as i64 }
}
pub fn TextGridTierNavigator_v_getStartTime(me: &TextGridTierNavigator, index: i64) -> f64 { trozo(me, index).0 }
pub fn TextGridTierNavigator_v_getEndTime(me: &TextGridTierNavigator, index: i64) -> f64 { trozo(me, index).1 }
pub fn TextGridTierNavigator_v_getLabel(me: &TextGridTierNavigator, index: i64) -> String { trozo(me, index).2 }
macro_rules! tiempo { ($($f:ident $i:ident $t:ident)*) => { $(pub fn $f(me: &TextGridTierNavigator, time: f64) -> i64 {
    let g = grada(me);
    if let Some(t) = g.as_any().downcast_ref::<IntervalTier>() { $i(t, time) } else { $t(g.as_any().downcast_ref::<TextTier>().expect("TextTier"), time) }
})* } }
tiempo!(TextGridTierNavigator_v_timeToLowIndex IntervalTier_timeToLowIndex AnyTier_timeToLowIndex
    TextGridTierNavigator_v_timeToIndex IntervalTier_timeToIndex AnyTier_timeToNearestIndex
    TextGridTierNavigator_v_timeToHighIndex IntervalTier_timeToHighIndex AnyTier_timeToHighIndex);
pub fn TextGridTierNavigator_v1_info(me: &TextGridTierNavigator) -> R<()> {
    let n = TextGridTierNavigator_v_getSize(me);
    MelderInfo_writeLine(&format!("\tNumber of matches: {} (from {})", TextGridTierNavigator_getNumberOfMatches(me)?, n));
    MelderInfo_writeLine(&format!("\t\tTopic labels only: {} (from {})", TextGridTierNavigator_getNumberOfTopicMatches(me)?, n));
    MelderInfo_writeLine(&format!("\t\tBefore labels only: {} (from {})", TextGridTierNavigator_getNumberOfBeforeMatches(me)?, n));
    MelderInfo_writeLine(&format!("\t\tAfter labels only: {} (from {})", TextGridTierNavigator_getNumberOfAfterMatches(me)?, n));
    MelderInfo_writeLine(&format!("\tMatch domain: {}", me.matchDomain.text()));
    Ok(())
}
// REVISAR: función kContext_combination_getText; función kMatchDomain_getText
pub fn NavigationContext_checkMatchDomain(me: &NavigationContext, matchDomain: kMatchDomain) -> R<()> {
    (|| -> R<()> {
        if matchDomain == kMatchDomain::BEFORE_START_TO_TOPIC_END {
            if !(me.combinationCriterion == kContext_combination::BEFORE || me.combinationCriterion != kContext_combination::BEFORE_AND_AFTER) { return throw(format!("You should not use the match domain <{}> if you don't always use Before in the matching where you use <{}>.", kMatchDomain::BEFORE_START_TO_TOPIC_END.text(), me.combinationCriterion.text())); }
        } else if matchDomain == kMatchDomain::BEFORE_START_TO_AFTER_END {
            if !(me.combinationCriterion == kContext_combination::BEFORE_AND_AFTER) { return throw(format!("You should not use the match domain <{}> if you don't always use Before and After in the matching where you use <{}>.", kMatchDomain::BEFORE_START_TO_AFTER_END.text(), me.combinationCriterion.text())); }
        } else if matchDomain == kMatchDomain::TOPIC_START_TO_AFTER_END {
            if !(me.combinationCriterion == kContext_combination::AFTER || me.combinationCriterion == kContext_combination::BEFORE_AND_AFTER) { return throw(format!("You should not use the match domain <{}> if you don't always use After in the matching where you use <{}>.", kMatchDomain::TOPIC_START_TO_AFTER_END.text(), me.combinationCriterion.text())); }
        } else if matchDomain == kMatchDomain::BEFORE_START_TO_BEFORE_END {
            if !(me.combinationCriterion == kContext_combination::BEFORE || me.combinationCriterion == kContext_combination::BEFORE_AND_AFTER) { return throw(format!("You should not use the match domain <{}> if you don't always use Before in the matching where you use <{}>.", kMatchDomain::BEFORE_START_TO_BEFORE_END.text(), me.combinationCriterion.text())); }
        } else if matchDomain == kMatchDomain::AFTER_START_TO_AFTER_END {
            if !(me.combinationCriterion == kContext_combination::AFTER || me.combinationCriterion == kContext_combination::BEFORE_AND_AFTER) { return throw(format!("You should not use the match domain <{}> if you don't always use After in the matching where you use <{}>.", kMatchDomain::AFTER_START_TO_AFTER_END.text(), me.combinationCriterion.text())); }
        }
        Ok(())
    })().context(|| "Invalid match domain.".into())
}
pub fn TextGridTierNavigator_modifyMatchDomain(me: &mut TextGridTierNavigator, matchDomain: kMatchDomain) -> R<()> {
    (|| -> R<()> {
        NavigationContext_checkMatchDomain(me.navigationContext.as_ref().unwrap(), matchDomain)?;
        me.matchDomain = matchDomain;
        Ok(())
    })().context(|| format!("{}: match domain not changed.", messageName(me)))
}
pub fn TextGridTierNavigator_create(me: &dyn Data, thee: &NavigationContext, mut matchDomain: kMatchDomain) -> R<TextGridTierNavigator> {
    (|| -> R<TextGridTierNavigator> {
        NavigationContext_checkMatchDomain(thee, matchDomain)?;
        let mut him = TextGridTierNavigator::default();
        { let g = funcion(me); Function_init(&mut him, g.xmin, g.xmax) };
        him.tier = guarda_grada(me);
        him.navigationContext = Some(Box::new(copia(thee)));
        him.beforeRange.last = 1;
        him.beforeRange.first = him.beforeRange.last;
        him.afterRange.last = 1;
        him.afterRange.first = him.afterRange.last;
        him.matchDomain = matchDomain;
        him.matchDomainAlignment = kMatchDomainAlignment::IS_ANYWHERE;
        Ok(him)
    })().context(|| "TextGridTierNavigator not created".into())
}
pub fn TextGrid_to_TextGridTierNavigator_topic(me: &TextGrid, tierNumber: i64, topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean, matchDomain: kMatchDomain) -> R<TextGridTierNavigator> {
    (|| -> R<TextGridTierNavigator> {
        let navigationContext = NavigationContext_createTopicOnly(topicLabels, topicCriterion, topicMatchBoolean)?;
        let thee = TextGrid_and_NavigationContext_to_TextGridTierNavigator(me, &navigationContext, tierNumber, matchDomain)?;
        Ok(thee)
    })().context(|| format!("{}: could not create TextGridTierNavigator.", messageName(me)))
}
pub fn TextGrid_and_NavigationContext_to_TextGridTierNavigator(me: &TextGrid, thee: &NavigationContext, mut tierNumber: i64, matchDomain: kMatchDomain) -> R<TextGridTierNavigator> {
    (|| -> R<TextGridTierNavigator> {
        let tier = &TextGrid_checkSpecifiedTierNumberWithinRange(me, tierNumber)?;
        let mut him = TextGridTierNavigator_create(*tier, thee, matchDomain)?;
        him.tierNumber = tierNumber;
        Ok(him)
    })().context(|| format!("{}: could not create TextGridTierNavigator.", messageName(me)))
}
pub fn TextGridTierNavigator_replaceNavigationContext(me: &mut TextGridTierNavigator, thee: &NavigationContext) -> R<()> {
    (|| -> R<()> {
        me.navigationContext.as_mut().unwrap().topicLabels = thee.topicLabels.clone();
        me.navigationContext.as_mut().unwrap().topicCriterion = thee.topicCriterion;
        me.navigationContext.as_mut().unwrap().topicMatchBoolean = thee.topicMatchBoolean;
        me.navigationContext.as_mut().unwrap().beforeLabels = thee.beforeLabels.clone();
        me.navigationContext.as_mut().unwrap().beforeCriterion = thee.beforeCriterion;
        me.navigationContext.as_mut().unwrap().beforeMatchBoolean = thee.beforeMatchBoolean;
        me.navigationContext.as_mut().unwrap().afterLabels = thee.afterLabels.clone();
        me.navigationContext.as_mut().unwrap().afterCriterion = thee.afterCriterion;
        me.navigationContext.as_mut().unwrap().afterMatchBoolean = thee.afterMatchBoolean;
        me.navigationContext.as_mut().unwrap().combinationCriterion = thee.combinationCriterion;
        me.navigationContext.as_mut().unwrap().excludeTopicMatch = thee.excludeTopicMatch;
        Ok(())
    })().context(|| format!("{}: could not replace navigation context.", messageName(me)))
}
pub fn TextGridTierNavigator_extractNavigationContext(me: &TextGridTierNavigator) -> R<NavigationContext> {
    (|| -> R<NavigationContext> {
        let mut thee = NavigationContext::default();
        thee.topicLabels = me.navigationContext.as_ref().unwrap().topicLabels.clone();
        thee.topicCriterion = me.navigationContext.as_ref().unwrap().topicCriterion;
        thee.topicMatchBoolean = me.navigationContext.as_ref().unwrap().topicMatchBoolean;
        thee.beforeLabels = me.navigationContext.as_ref().unwrap().beforeLabels.clone();
        thee.beforeCriterion = me.navigationContext.as_ref().unwrap().beforeCriterion;
        thee.beforeMatchBoolean = me.navigationContext.as_ref().unwrap().beforeMatchBoolean;
        thee.afterLabels = me.navigationContext.as_ref().unwrap().afterLabels.clone();
        thee.afterCriterion = me.navigationContext.as_ref().unwrap().afterCriterion;
        thee.combinationCriterion = me.navigationContext.as_ref().unwrap().combinationCriterion;
        thee.afterMatchBoolean = me.navigationContext.as_ref().unwrap().afterMatchBoolean;
        thee.excludeTopicMatch = me.navigationContext.as_ref().unwrap().excludeTopicMatch;
        Ok(thee)
    })().context(|| format!("{}: could not extract navigation context.", messageName(me)))
}
// REVISAR: campo o:Function.classInfo
pub fn TextGridTierNavigator_replaceTier(me: &mut TextGridTierNavigator, thee: &TextGrid, tierNumber: i64) -> R<()> {
    (|| -> R<()> {
        let tier = &TextGrid_checkSpecifiedTierNumberWithinRange(thee, tierNumber)?;
        if !(isa(&*grada(me), "IntervalTier") == isa(*tier, "IntervalTier")) { return throw("The tier should be of the same type as the one you want to replace."); }
        me.tier = guarda_grada(*tier);
        me.xmin = thee.xmin;
        me.xmax = thee.xmax;
        me.currentTopicIndex = 0;
        Ok(())
    })().context(|| format!("{}: cannot replace the tier.", messageName(me)))
}
pub fn TextGridTierNavigator_modifyBeforeRange(me: &mut TextGridTierNavigator, from: i64, to: i64) -> R<()> {
    if !(from > 0 && to > 0) { return throw("Both numbers in the Before range should be positive."); }
    me.beforeRange.first = min(from, to);
    me.beforeRange.last = max(from, to);
    Ok(())
}
pub fn TextGridTierNavigator_modifyAfterRange(me: &mut TextGridTierNavigator, from: i64, to: i64) -> R<()> {
    if !(from > 0 && to > 0) { return throw("Both numbers in the after range should be positive."); }
    me.afterRange.first = min(from, to);
    me.afterRange.last = max(from, to);
    Ok(())
}
pub fn TextGridTierNavigator_modifyTopicCriterion(me: &mut TextGridTierNavigator, newCriterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    NavigationContext_modifyTopicCriterion(me.navigationContext.as_mut().unwrap(), newCriterion, matchBoolean)?;
    Ok(())
}
pub fn TextGridTierNavigator_modifyBeforeCriterion(me: &mut TextGridTierNavigator, newCriterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    NavigationContext_modifyBeforeCriterion(me.navigationContext.as_mut().unwrap(), newCriterion, matchBoolean)?;
    Ok(())
}
pub fn TextGridTierNavigator_modifyAfterCriterion(me: &mut TextGridTierNavigator, newCriterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    NavigationContext_modifyAfterCriterion(me.navigationContext.as_mut().unwrap(), newCriterion, matchBoolean)?;
    Ok(())
}
pub fn TextGridTierNavigator_modifyUseCriterion(me: &mut TextGridTierNavigator, newUse: kContext_combination, excludeTopicMatch: bool) -> R<()> {
    NavigationContext_modifyUseCriterion(me.navigationContext.as_mut().unwrap(), newUse, excludeTopicMatch)?;
    Ok(())
}
pub fn TextGridTierNavigator_isTopicMatch(me: &TextGridTierNavigator, index: i64) -> R<bool> {
    let label = TextGridTierNavigator_v_getLabel(me, index);
    Ok(NavigationContext_isTopicLabel(me.navigationContext.as_ref().unwrap(), &label)?)
}
pub fn TextGridTierNavigator_findBeforeIndex(me: &TextGridTierNavigator, topicIndex: i64) -> R<i64> {
    if me.navigationContext.as_ref().unwrap().beforeLabels.is_none() {
        return Ok(0);
    }
    if topicIndex - me.beforeRange.first < 1 || topicIndex > TextGridTierNavigator_v_getSize(me) {
        return Ok(0);
    }
    let startIndex = max(1, topicIndex - me.beforeRange.first);
    let endIndex = max(1, topicIndex - me.beforeRange.last);
    for index in (endIndex..=startIndex).rev() {
        let label = TextGridTierNavigator_v_getLabel(me, index);
        if NavigationContext_isBeforeLabel(me.navigationContext.as_ref().unwrap(), &label)? {
            return Ok(index);
        }
    }
    Ok(0)
}
pub fn TextGridTierNavigator_findAfterIndex(me: &TextGridTierNavigator, topicIndex: i64) -> R<i64> {
    if me.navigationContext.as_ref().unwrap().afterLabels.is_none() {
        return Ok(0);
    }
    let mySize = TextGridTierNavigator_v_getSize(me);
    if topicIndex + me.afterRange.first > mySize || topicIndex < 1 {
        return Ok(0);
    }
    let startInterval = min(mySize, topicIndex + me.afterRange.last);
    let endInterval = min(mySize, topicIndex + me.afterRange.last);
    for index in startInterval..=endInterval {
        let label = TextGridTierNavigator_v_getLabel(me, index);
        if NavigationContext_isAfterLabel(me.navigationContext.as_ref().unwrap(), &label)? {
            return Ok(index);
        }
    }
    Ok(0)
}
pub fn TextGridTierNavigator_getNumberOfAfterMatches(me: &TextGridTierNavigator) -> R<i64> {
    if me.navigationContext.as_ref().unwrap().afterLabels.as_ref().unwrap().numberOfStrings == 0 {
        return Ok(0);
    }
    let mut numberOfMatches = 0;
    for index in 1..=TextGridTierNavigator_v_getSize(me) {
        let label = TextGridTierNavigator_v_getLabel(me, index);
        if NavigationContext_isAfterLabel(me.navigationContext.as_ref().unwrap(), &label)? {
            numberOfMatches += 1;
        }
    }
    Ok(numberOfMatches)
}
pub fn TextGridTierNavigator_getNumberOfBeforeMatches(me: &TextGridTierNavigator) -> R<i64> {
    if me.navigationContext.as_ref().unwrap().beforeLabels.as_ref().unwrap().numberOfStrings == 0 {
        return Ok(0);
    }
    let mut numberOfMatches = 0;
    for index in 1..=TextGridTierNavigator_v_getSize(me) {
        let label = TextGridTierNavigator_v_getLabel(me, index);
        if NavigationContext_isBeforeLabel(me.navigationContext.as_ref().unwrap(), &label)? {
            numberOfMatches += 1;
        }
    }
    Ok(numberOfMatches)
}
pub fn TextGridTierNavigator_getNumberOfTopicOnlyMatches(me: &TextGridTierNavigator) -> R<i64> {
    if me.navigationContext.as_ref().unwrap().topicLabels.as_ref().unwrap().numberOfStrings == 0 {
        return Ok(0);
    }
    let mut numberOfMatches = 0;
    for index in 1..=TextGridTierNavigator_v_getSize(me) {
        let label = TextGridTierNavigator_v_getLabel(me, index);
        if NavigationContext_isTopicLabel(me.navigationContext.as_ref().unwrap(), &label)? {
            numberOfMatches += 1;
        }
    }
    Ok(numberOfMatches)
}
pub fn TextGridTierNavigator_isMatch(me: &TextGridTierNavigator, topicIndex: i64, mut out_beforeIndex: Option<&mut i64>, mut out_afterIndex: Option<&mut i64>) -> R<bool> {
    if topicIndex < 1 && topicIndex > TextGridTierNavigator_v_getSize(me) {
        return Ok(false);
    }
    let isTopicMatch = (if me.navigationContext.as_ref().unwrap().excludeTopicMatch { true } else { TextGridTierNavigator_isTopicMatch(me, topicIndex)? });
    if !isTopicMatch || me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::NO_BEFORE_AND_NO_AFTER {
        if let Some(out_beforeIndex) = out_beforeIndex.as_deref_mut() {
            *out_beforeIndex = 0;
        }
        if let Some(out_afterIndex) = out_afterIndex.as_deref_mut() {
            *out_afterIndex = 0;
        }
        return Ok(isTopicMatch);
    }
    let mut isMatch = false;
    let mut beforeIndex = 0;
    let mut afterIndex = 0;
    if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE_AND_AFTER {
        isMatch = ({ beforeIndex = TextGridTierNavigator_findBeforeIndex(me, topicIndex)?; beforeIndex } > 0) && ({ afterIndex = TextGridTierNavigator_findAfterIndex(me, topicIndex)?; afterIndex } > 0);
    } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::AFTER {
        isMatch = { afterIndex = TextGridTierNavigator_findAfterIndex(me, topicIndex)?; afterIndex } > 0;
    } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE {
        isMatch = { beforeIndex = TextGridTierNavigator_findBeforeIndex(me, topicIndex)?; beforeIndex } > 0;
    } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE_OR_AFTER_OR_BOTH {
        isMatch = ({ beforeIndex = TextGridTierNavigator_findBeforeIndex(me, topicIndex)?; beforeIndex } > 0) || ({ afterIndex = TextGridTierNavigator_findAfterIndex(me, topicIndex)?; afterIndex } > 0);
    } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE_OR_AFTER_NOT_BOTH {
        isMatch = ({ beforeIndex = TextGridTierNavigator_findBeforeIndex(me, topicIndex)?; beforeIndex } > 0) != ({ afterIndex = TextGridTierNavigator_findAfterIndex(me, topicIndex)?; afterIndex } > 0);
    }
    if let Some(out_beforeIndex) = out_beforeIndex.as_deref_mut() {
        *out_beforeIndex = beforeIndex;
    }
    if let Some(out_afterIndex) = out_afterIndex.as_deref_mut() {
        *out_afterIndex = afterIndex;
    }
    Ok(isMatch)
}
pub fn TextGridTierNavigator_getNumberOfMatches(me: &TextGridTierNavigator) -> R<i64> {
    let mut numberOfMatches = 0;
    for index in 1..=TextGridTierNavigator_v_getSize(me) {
        if TextGridTierNavigator_isMatch(me, index, None, None)? {
            numberOfMatches += 1;
        }
    }
    Ok(numberOfMatches)
}
pub fn TextGridTierNavigator_getNumberOfTopicMatches(me: &TextGridTierNavigator) -> R<i64> {
    let mut numberOfMatches = 0;
    for index in 1..=TextGridTierNavigator_v_getSize(me) {
        if TextGridTierNavigator_isTopicMatch(me, index)? {
            numberOfMatches += 1;
        }
    }
    Ok(numberOfMatches)
}
// REVISAR: función Melder_crash
pub fn TextGridTierNavigator_getMatchDomain(me: &TextGridTierNavigator, matchDomain: kMatchDomain, topicIndex: i64, beforeIndex: i64, afterIndex: i64, mut out_startTime: Option<&mut f64>, mut out_endTime: Option<&mut f64>) {
    let mut startTime = 0.0;
    let mut endTime = 0.0;
    if matchDomain == kMatchDomain::MATCH_START_TO_MATCH_END {
        if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::NO_BEFORE_AND_NO_AFTER {
            startTime = TextGridTierNavigator_v_getStartTime(me, topicIndex);
            endTime = TextGridTierNavigator_v_getEndTime(me, topicIndex);
        } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE {
            startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
            endTime = TextGridTierNavigator_v_getEndTime(me, if me.navigationContext.as_ref().unwrap().excludeTopicMatch { beforeIndex } else { topicIndex });
        } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::AFTER {
            startTime = TextGridTierNavigator_v_getStartTime(me, if me.navigationContext.as_ref().unwrap().excludeTopicMatch { afterIndex } else { topicIndex });
            endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
        } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE_AND_AFTER {
            startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
            endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
        } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE_OR_AFTER_NOT_BOTH {
            if beforeIndex > 0 {
                startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
                endTime = TextGridTierNavigator_v_getEndTime(me, if me.navigationContext.as_ref().unwrap().excludeTopicMatch { beforeIndex } else { topicIndex });
            } else {
                startTime = TextGridTierNavigator_v_getStartTime(me, if me.navigationContext.as_ref().unwrap().excludeTopicMatch { afterIndex } else { topicIndex });
                endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
            }
        } else if me.navigationContext.as_ref().unwrap().combinationCriterion == kContext_combination::BEFORE_OR_AFTER_OR_BOTH {
            if beforeIndex > 0 && afterIndex > 0 {
                startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
                endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
            } else if beforeIndex > 0 {
                startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
                endTime = TextGridTierNavigator_v_getEndTime(me, if me.navigationContext.as_ref().unwrap().excludeTopicMatch { beforeIndex } else { topicIndex });
            } else {
                startTime = TextGridTierNavigator_v_getStartTime(me, if me.navigationContext.as_ref().unwrap().excludeTopicMatch { afterIndex } else { topicIndex });
                endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
            }
        }
    } else if matchDomain == kMatchDomain::TOPIC_START_TO_TOPIC_END {
        startTime = TextGridTierNavigator_v_getStartTime(me, topicIndex);
        endTime = TextGridTierNavigator_v_getEndTime(me, topicIndex);
    } else if matchDomain == kMatchDomain::BEFORE_START_TO_TOPIC_END {
        startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
        endTime = TextGridTierNavigator_v_getEndTime(me, topicIndex);
    } else if matchDomain == kMatchDomain::TOPIC_START_TO_AFTER_END {
        startTime = TextGridTierNavigator_v_getStartTime(me, topicIndex);
        endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
    } else if matchDomain == kMatchDomain::BEFORE_START_TO_AFTER_END {
        startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
        endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
    } else if matchDomain == kMatchDomain::BEFORE_START_TO_BEFORE_END {
        startTime = TextGridTierNavigator_v_getStartTime(me, beforeIndex);
        endTime = TextGridTierNavigator_v_getEndTime(me, beforeIndex);
    } else if matchDomain == kMatchDomain::AFTER_START_TO_AFTER_END {
        startTime = TextGridTierNavigator_v_getStartTime(me, afterIndex);
        endTime = TextGridTierNavigator_v_getEndTime(me, afterIndex);
    } else {
        panic!("Unknown domain {}", matchDomain.0);
    }
    if let Some(out_startTime) = out_startTime.as_deref_mut() {
        *out_startTime = startTime;
    }
    if let Some(out_endTime) = out_endTime.as_deref_mut() {
        *out_endTime = endTime;
    }
}
pub fn TextGridTierNavigator_setCurrentAtTime(me: &mut TextGridTierNavigator, time: f64) -> i64 {
    me.currentTopicIndex = TextGridTierNavigator_v_timeToIndex(me, time);
    me.currentTopicIndex
}
pub fn TextGridTierNavigator_findNext(me: &mut TextGridTierNavigator) -> R<i64> {
    let currentTopicIndex = me.currentTopicIndex;
    let size = TextGridTierNavigator_v_getSize(me);
    for index in currentTopicIndex + 1..=size {
        if TextGridTierNavigator_isMatch(me, index, None, None)? {
            me.currentTopicIndex = index;
            return Ok(index);
        }
    }
    me.currentTopicIndex = size + 1;
    Ok(me.currentTopicIndex)
}
pub fn TextGridTierNavigator_findNextAfterTime(me: &mut TextGridTierNavigator, time: f64) -> R<i64> {
    TextGridTierNavigator_setCurrentAtTime(me, time);
    Ok(TextGridTierNavigator_findNext(me)?)
}
pub fn TextGridTierNavigator_findPrevious(me: &mut TextGridTierNavigator) -> R<i64> {
    let currentTopicIndex = me.currentTopicIndex;
    for index in (0 + 1..=currentTopicIndex - 1).rev() {
        if TextGridTierNavigator_isMatch(me, index, None, None)? {
            me.currentTopicIndex = index;
            return Ok(index);
        }
    }
    me.currentTopicIndex = 0;
    Ok(0)
}
pub fn TextGridTierNavigator_findPreviousBeforeTime(me: &mut TextGridTierNavigator, time: f64) -> R<i64> {
    TextGridTierNavigator_setCurrentAtTime(me, time);
    Ok(TextGridTierNavigator_findPrevious(me)?)
}
pub fn TextGridTierNavigator_getIndex(me: &TextGridTierNavigator, where_: kContext_where) -> R<i64> {
    if me.currentTopicIndex == 0 || me.currentTopicIndex > TextGridTierNavigator_v_getSize(me) {
        return Ok(0);
    }
    let index = (if where_ == kContext_where::TOPIC { me.currentTopicIndex } else { if where_ == kContext_where::BEFORE { TextGridTierNavigator_findBeforeIndex(me, me.currentTopicIndex)? } else { if where_ == kContext_where::AFTER { TextGridTierNavigator_findAfterIndex(me, me.currentTopicIndex)? } else { 0 } } });
    Ok((if index > TextGridTierNavigator_v_getSize(me) { 0 } else { index }))
}
pub fn TextGridTierNavigator_getStartTime(me: &TextGridTierNavigator, where_: kContext_where) -> R<f64> {
    let index = TextGridTierNavigator_getIndex(me, where_)?;
    Ok(TextGridTierNavigator_v_getStartTime(me, index))
}
pub fn TextGridTierNavigator_getLabel(me: &TextGridTierNavigator, where_: kContext_where) -> R<String> {
    let index = TextGridTierNavigator_getIndex(me, where_)?;
    Ok(TextGridTierNavigator_v_getLabel(me, index))
}
pub fn TextGridTierNavigator_getEndTime(me: &TextGridTierNavigator, where_: kContext_where) -> R<f64> {
    let index = TextGridTierNavigator_getIndex(me, where_)?;
    Ok(TextGridTierNavigator_v_getEndTime(me, index))
}
