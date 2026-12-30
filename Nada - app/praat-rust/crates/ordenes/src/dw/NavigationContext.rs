// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/NavigationContext.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
fn casa(x: &Option<Box<Strings>>, label: &str, criterion: kMelder_string, comparison: kMatchBoolean) -> R<bool> { STRVEChasMatch(&x.as_ref().unwrap().strings.iter().map(|x| x.clone().unwrap_or_default()).collect::<Vec<_>>(), label, criterion, comparison) }
pub fn STRVEChasMatch(labels: &[String], label: &str, criterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<bool> {
    let mut match_ = true;
    if matchBoolean == kMatchBoolean::OR_ {
        for istring in 1..=labels.len() as i64 {
            if Melder_stringMatchesCriterion(label, criterion, &labels[u(istring)], true)? {
                return Ok(true);
            }
        }
        match_ = false;
    } else {
        for istring in 1..=labels.len() as i64 {
            if !{ match_ = match_ && Melder_stringMatchesCriterion(label, criterion, &labels[u(istring)], true)?; match_ } {
                return Ok(false);
            }
        }
        match_ = true;
    }
    Ok(match_)
}
pub fn NavigationContext_createTopicOnly(topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean) -> R<NavigationContext> {
    (|| -> R<NavigationContext> {
        let me = NavigationContext_create(topicLabels, topicCriterion, topicMatchBoolean, &[], kMelder_string::EQUAL_TO, kMatchBoolean::OR_, &[], kMelder_string::EQUAL_TO, kMatchBoolean::OR_, kContext_combination::NO_BEFORE_AND_NO_AFTER, false)?;
        Ok(me)
    })().context(|| "NavigationContext could not be created for Topic.".into())
}
pub fn NavigationContext_createBeforeAndTopic(topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean, beforeLabels: &[String], beforeCriterion: kMelder_string, beforeMatchBoolean: kMatchBoolean) -> R<NavigationContext> {
    (|| -> R<NavigationContext> {
        let me = NavigationContext_create(topicLabels, topicCriterion, topicMatchBoolean, beforeLabels, beforeCriterion, kMatchBoolean::OR_, &[], kMelder_string::EQUAL_TO, kMatchBoolean::OR_, kContext_combination::BEFORE, false)?;
        Ok(me)
    })().context(|| "NavigationContext could not be created for Topic.".into())
}
pub fn Strings_createAsUniqueTokens(strings: &[String], where_: &str) -> R<Strings> {
    let me = Strings_createFromSTRVEC(strings);
    let mut thee = copia(&me);
    Strings_sort(&mut thee);
    for istring in 2..=thee.numberOfStrings {
        if (s(&thee.strings[u(istring)]) == s(&thee.strings[u(istring - 1)])) { return throw(format!("The {} labels should be unique, however \"{}\" occurs more than once.", where_, s(&thee.strings[u(istring)]))); }
    }
    Ok(me)
}
pub fn NavigationContext_create(topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean, beforeLabels: &[String], beforeCriterion: kMelder_string, beforeMatchBoolean: kMatchBoolean, afterLabels: &[String], afterCriterion: kMelder_string, afterMatchBoolean: kMatchBoolean, combinationCriterion: kContext_combination, excludeTopicMatch: bool) -> R<NavigationContext> {
    (|| -> R<NavigationContext> {
        if (excludeTopicMatch && combinationCriterion == kContext_combination::NO_BEFORE_AND_NO_AFTER) { return throw("You should not exclude Before & After & Topic from matching. One of the three should be included."); }
        let mut me = NavigationContext::default();
        me.topicLabels = Some(Box::new(Strings_createAsUniqueTokens(topicLabels, "Topic")?));
        me.topicCriterion = topicCriterion;
        me.topicMatchBoolean = topicMatchBoolean;
        me.beforeLabels = Some(Box::new(Strings_createAsUniqueTokens(beforeLabels, "Before")?));
        me.beforeCriterion = beforeCriterion;
        me.beforeMatchBoolean = beforeMatchBoolean;
        me.afterLabels = Some(Box::new(Strings_createAsUniqueTokens(afterLabels, "After")?));
        me.afterCriterion = afterCriterion;
        me.afterMatchBoolean = afterMatchBoolean;
        me.combinationCriterion = combinationCriterion;
        if combinationCriterion == kContext_combination::BEFORE && beforeLabels.len() as i64 == 0 {
            Strings_insert(me.beforeLabels.as_mut().unwrap(), 1, "")?;
        } else if combinationCriterion == kContext_combination::AFTER && afterLabels.len() as i64 == 0 {
            Strings_insert(me.afterLabels.as_mut().unwrap(), 1, "")?;
        } else if combinationCriterion == kContext_combination::BEFORE_AND_AFTER || combinationCriterion == kContext_combination::BEFORE_OR_AFTER_NOT_BOTH || combinationCriterion == kContext_combination::BEFORE_OR_AFTER_OR_BOTH {
            if beforeLabels.len() as i64 == 0 {
                Strings_insert(me.beforeLabels.as_mut().unwrap(), 1, "")?;
            }
            if afterLabels.len() as i64 == 0 {
                Strings_insert(me.afterLabels.as_mut().unwrap(), 1, "")?;
            }
        }
        me.excludeTopicMatch = excludeTopicMatch;
        Ok(me)
    })().context(|| "NavigationContext could not be created.".into())
}
pub fn Strings_checkIfUniqueLabels(me: &Strings) -> R<()> {
    let distributions = Strings_to_Distributions(me)?;
    if !(distributions.numberOfRows != me.numberOfStrings) { return throw("There should be no duplicate labels."); }
    Ok(())
}
pub fn NavigationContext_replaceTopicLabels(me: &mut NavigationContext, labels: &Strings) -> R<()> {
    (|| -> R<()> {
        Strings_checkIfUniqueLabels(labels)?;
        me.topicLabels = Some(Box::new(copia(labels)));
        Ok(())
    })().context(|| format!("{}: cannot replace Topic labels from {}.", messageName(me), messageName(labels)))
}
pub fn NavigationContext_replaceBeforeLabels(me: &mut NavigationContext, labels: &Strings) -> R<()> {
    (|| -> R<()> {
        Strings_checkIfUniqueLabels(labels)?;
        me.beforeLabels = Some(Box::new(copia(labels)));
        Ok(())
    })().context(|| format!("{}: cannot replace Before labels from {}.", messageName(me), messageName(labels)))
}
pub fn NavigationContext_replaceAfterLabels(me: &mut NavigationContext, labels: &Strings) -> R<()> {
    (|| -> R<()> {
        Strings_checkIfUniqueLabels(labels)?;
        me.afterLabels = Some(Box::new(copia(labels)));
        Ok(())
    })().context(|| format!("{}: cannot replace After labels from {}.", messageName(me), messageName(labels)))
}
pub fn NavigationContext_modifyTopicCriterion(me: &mut NavigationContext, criterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    if !(me.topicLabels.is_some() && me.topicLabels.as_ref().unwrap().numberOfStrings > 0) { return throw("There are no Topic labels."); }
    me.topicCriterion = criterion;
    me.topicMatchBoolean = matchBoolean;
    Ok(())
}
pub fn NavigationContext_modifyBeforeCriterion(me: &mut NavigationContext, criterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    if !(me.beforeLabels.is_some() && me.beforeLabels.as_ref().unwrap().numberOfStrings > 0) { return throw("There are no Before labels."); }
    me.beforeCriterion = criterion;
    me.beforeMatchBoolean = matchBoolean;
    Ok(())
}
pub fn NavigationContext_modifyAfterCriterion(me: &mut NavigationContext, criterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    if !(me.afterLabels.is_some() && me.afterLabels.as_ref().unwrap().numberOfStrings > 0) { return throw("There are no After labels."); }
    me.afterCriterion = criterion;
    me.afterMatchBoolean = matchBoolean;
    Ok(())
}
// REVISAR: función kContext_combination_getText
pub fn NavigationContext_modifyUseCriterion(me: &mut NavigationContext, combinationCriterion: kContext_combination, excludeTopicMatch: bool) -> R<()> {
    let hasBefore = (me.beforeLabels.is_some() && me.beforeLabels.as_ref().unwrap().strings.len() as i64 > 0);
    let hasAfter = (me.afterLabels.is_some() && me.afterLabels.as_ref().unwrap().strings.len() as i64 > 0);
    if combinationCriterion == kContext_combination::BEFORE {
        if !(hasBefore) { return throw(format!("For the {} criterion the NavigationContext should have Before labels.", combinationCriterion.text())); }
    }
    if combinationCriterion == kContext_combination::AFTER {
        if !(hasAfter) { return throw(format!("For the {} criterion the NavigationContext should have After labels.", combinationCriterion.text())); }
    }
    if combinationCriterion == kContext_combination::BEFORE_AND_AFTER || combinationCriterion == kContext_combination::BEFORE_OR_AFTER_NOT_BOTH || combinationCriterion == kContext_combination::BEFORE_OR_AFTER_OR_BOTH {
        if !(hasBefore && hasAfter) { return throw(format!("For the {} criterion the NavigationContext should have Before and After labels.", combinationCriterion.text())); }
    }
    if excludeTopicMatch {
        if !(hasBefore || hasAfter) { return throw(format!("For the {} criterion the NavigationContext should have Before or After labels.", combinationCriterion.text())); }
    }
    me.excludeTopicMatch = excludeTopicMatch;
    me.combinationCriterion = combinationCriterion;
    Ok(())
}
pub fn NavigationContext_isTopicLabel(me: &NavigationContext, label: &str) -> R<bool> {
    Ok((me.topicLabels.is_some() && casa(&me.topicLabels, label, me.topicCriterion, me.topicMatchBoolean)?))
}
pub fn NavigationContext_isBeforeLabel(me: &NavigationContext, label: &str) -> R<bool> {
    Ok((me.beforeLabels.is_some() && casa(&me.beforeLabels, label, me.beforeCriterion, me.beforeMatchBoolean)?))
}
pub fn NavigationContext_isAfterLabel(me: &NavigationContext, label: &str) -> R<bool> {
    Ok((me.afterLabels.is_some() && casa(&me.afterLabels, label, me.afterCriterion, me.afterMatchBoolean)?))
}
