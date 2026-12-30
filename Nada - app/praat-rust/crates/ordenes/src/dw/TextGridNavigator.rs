// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/TextGridNavigator.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn TextGridNavigator_checkTierNumberNotInUse(me: &TextGridNavigator, tierNumber: i64) -> R<()> {
    for inum in 1..=me.tierNavigators.at.len() as i64 {
        let tn = &me.tierNavigators.at[u(inum)];
        if !(tn.tierNumber != tierNumber) { return throw("The tiernumber you want to add is already in use."); }
    }
    Ok(())
}
pub fn TextGrid_and_NavigationContext_to_TextGridNavigator(textgrid: &TextGrid, navigationContext: &NavigationContext, tierNumber: i64, matchDomain: kMatchDomain) -> R<TextGridNavigator> {
    (|| -> R<TextGridNavigator> {
        let thee = TextGrid_and_NavigationContext_to_TextGridTierNavigator(textgrid, navigationContext, tierNumber, matchDomain)?;
        let mut me = TextGridNavigator::default();
        Function_init(&mut me, textgrid.xmin, textgrid.xmax);
        me.tierNavigators.at.push(thee);
        Ok(me)
    })().context(|| format!("TextGridNavigator could not be created from {} and {}", messageName(textgrid), messageName(navigationContext)))
}
pub fn TextGridNavigator_createSimple(xmin: f64, xmax: f64, tierNumber: i64, topicLabels: &[String]) -> R<TextGridNavigator> {
    let mut me = TextGridNavigator::default();
    Function_init(&mut me, xmin, xmax);
    let navigationContext = NavigationContext_createTopicOnly(topicLabels, kMelder_string::EQUAL_TO, kMatchBoolean::OR_)?;
    let tier = IntervalTier_create(xmin, xmax)?;
    let mut tgtn = TextGridTierNavigator_create(&tier, &navigationContext, kMatchDomain::TOPIC_START_TO_TOPIC_END)?;
    tgtn.tierNumber = tierNumber;
    me.tierNavigators.at.push(tgtn);
    Ok(me)
}
pub fn TextGridTierNavigator_to_TextGridNavigator(me: &TextGridTierNavigator) -> R<TextGridNavigator> {
    (|| -> R<TextGridNavigator> {
        let mut thee = TextGridNavigator::default();
        Function_init(&mut thee, me.xmin, me.xmax);
        let mut tn = copia(me);
        tn.matchDomainAlignment = kMatchDomainAlignment::IS_ANYWHERE;
        thee.tierNavigators.at.push(tn);
        Ok(thee)
    })().context(|| format!("{}: could not create TextGridNavigator.", messageName(me)))
}
pub fn TextGrid_to_TextGridNavigator_topicSearch(me: &TextGrid, tierNumber: i64, topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean, matchDomain: kMatchDomain) -> R<TextGridNavigator> {
    (|| -> R<TextGridNavigator> {
        let tn = TextGrid_to_TextGridTierNavigator_topic(me, tierNumber, topicLabels, topicCriterion, topicMatchBoolean, matchDomain)?;
        let thee = TextGridTierNavigator_to_TextGridNavigator(&tn)?;
        Ok(thee)
    })().context(|| format!("{}: could not create TextGridNavigator from TextGrid.", messageName(me)))
}
pub fn TextGrid_to_TextGridNavigator(me: &TextGrid, tierNumber: i64, topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean, beforeLabels: &[String], beforeCriterion: kMelder_string, beforeMatchBoolean: kMatchBoolean, afterLabels: &[String], afterCriterion: kMelder_string, afterMatchBoolean: kMatchBoolean, combinationCriterion: kContext_combination, excludeTopic: bool, matchDomain: kMatchDomain) -> R<TextGridNavigator> {
    (|| -> R<TextGridNavigator> {
        let navigationContext = NavigationContext_create(topicLabels, topicCriterion, topicMatchBoolean, beforeLabels, beforeCriterion, beforeMatchBoolean, afterLabels, afterCriterion, afterMatchBoolean, combinationCriterion, excludeTopic)?;
        let thee = TextGrid_and_NavigationContext_to_TextGridTierNavigator(me, &navigationContext, tierNumber, matchDomain)?;
        let him = TextGridTierNavigator_to_TextGridNavigator(&thee)?;
        Ok(him)
    })().context(|| format!("{}: could not create TextGridTierNavigator from TextGrid.", messageName(me)))
}
pub fn TextGridNavigator_and_TextGrid_addSearchTier(me: &mut TextGridNavigator, thee: &TextGrid, tierNumber: i64, topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean, beforeLabels: &[String], beforeCriterion: kMelder_string, beforeMatchBoolean: kMatchBoolean, afterLabels: &[String], afterCriterion: kMelder_string, afterMatchBoolean: kMatchBoolean, combinationCriterion: kContext_combination, excludeTopic: bool, matchDomain: kMatchDomain, matchDomainAlignment: kMatchDomainAlignment) -> R<()> {
    (|| -> R<()> {
        TextGrid_checkSpecifiedTierNumberWithinRange(thee, tierNumber)?;
        TextGridNavigator_checkTierNumberNotInUse(me, tierNumber)?;
        let navigationContext = NavigationContext_create(topicLabels, topicCriterion, topicMatchBoolean, beforeLabels, beforeCriterion, beforeMatchBoolean, afterLabels, afterCriterion, afterMatchBoolean, combinationCriterion, excludeTopic)?;
        let him = TextGrid_and_NavigationContext_to_TextGridTierNavigator(thee, &navigationContext, tierNumber, matchDomain)?;
        TextGridNavigator_addTextGridTierNavigator(me, &him, matchDomainAlignment)?;
        Ok(())
    })().context(|| format!("{}: could not add search tier from TextGrid.", messageName(me)))
}
pub fn TextGridNavigator_and_TextGrid_addSearchTier_topicOnly(me: &mut TextGridNavigator, thee: &TextGrid, tierNumber: i64, topicLabels: &[String], topicCriterion: kMelder_string, topicMatchBoolean: kMatchBoolean, matchDomain: kMatchDomain, matchDomainAlignment: kMatchDomainAlignment) -> R<()> {
    (|| -> R<()> {
        TextGridNavigator_and_TextGrid_addSearchTier(me, thee, tierNumber, topicLabels, topicCriterion, topicMatchBoolean, &[], kMelder_string::EQUAL_TO, kMatchBoolean::OR_, &[], kMelder_string::EQUAL_TO, kMatchBoolean::OR_, kContext_combination::NO_BEFORE_AND_NO_AFTER, false, matchDomain, matchDomainAlignment)?;
        Ok(())
    })().context(|| format!("{}: could not add search topic tier from TextGrid.", messageName(me)))
}
pub fn TextGridNavigator_addNewTierNavigation(me: &mut TextGridNavigator, thee: &TextGrid, navigationContext: &NavigationContext, tierNumber: i64, matchDomain: kMatchDomain, matchDomainAlignment: kMatchDomainAlignment) -> R<()> {
    (|| -> R<()> {
        TextGrid_checkSpecifiedTierNumberWithinRange(thee, tierNumber)?;
        TextGridNavigator_checkTierNumberNotInUse(me, tierNumber)?;
        let mut tn = TextGrid_and_NavigationContext_to_TextGridTierNavigator(thee, navigationContext, tierNumber, matchDomain)?;
        tn.matchDomainAlignment = matchDomainAlignment;
        me.tierNavigators.at.push(tn);
        Ok(())
    })().context(|| format!("{}: a new tier navigator could not be added.", messageName(me)))
}
pub fn TextGridNavigator_addTextGridTierNavigator(me: &mut TextGridNavigator, thee: &TextGridTierNavigator, matchDomainAlignment: kMatchDomainAlignment) -> R<()> {
    (|| -> R<()> {
        for inum in 1..=me.tierNavigators.at.len() as i64 {
            let tn = &mut me.tierNavigators.at[u(inum)];
            if !(tn.tierNumber != thee.tierNumber) { return throw("The tiernumber of the tier you want tor add is already in use."); }
        }
        let mut tn = copia(thee);
        tn.matchDomainAlignment = matchDomainAlignment;
        me.tierNavigators.at.push(tn);
        Ok(())
    })().context(|| format!("{}: could not add TextGridTierNavigator.", messageName(me)))
}
pub fn TextGridNavigator_checkNavigatorNumberFromTierNumber(me: &TextGridNavigator, tierNumber: i64) -> R<i64> {
    let mut navigatorNumber = 0;
    for i in 1..=me.tierNavigators.at.len() as i64 {
        if me.tierNavigators.at[u(i)].tierNumber == tierNumber {
            navigatorNumber = i;
            break;
        }
    }
    if !(navigatorNumber > 0) { return throw(format!("Tier number ({}) not used.", tierNumber)); }
    Ok(navigatorNumber)
}
pub fn TextGridNavigator_replaceNavigationContext(me: &mut TextGridNavigator, thee: &NavigationContext, tierNumber: i64) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_replaceNavigationContext(tn, thee)?;
        Ok(())
    })().context(|| format!("{}: could not replace navigation context.", messageName(me)))
}
pub fn TextGridNavigator_extractNavigationContext(me: &mut TextGridNavigator, tierNumber: i64) -> R<NavigationContext> {
    (|| -> R<NavigationContext> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &me.tierNavigators.at[u(navigatorNumber)];
        Ok(TextGridTierNavigator_extractNavigationContext(tn)?)
    })().context(|| format!("{}: could not extract navigation context.", messageName(me)))
}
// REVISAR: campo o:Function.classInfo
pub fn TextGridNavigator_replaceTiers(me: &mut TextGridNavigator, thee: &TextGrid) -> R<()> {
    (|| -> R<()> {
        for inum in 1..=me.tierNavigators.at.len() as i64 {
            let tn = &mut me.tierNavigators.at[u(inum)];
            let mut tierNumber = tn.tierNumber;
            if !(tierNumber <= thee.tiers.as_ref().unwrap().items.len() as i64) { return throw("The number of tiers in the TextGrid is too small."); }
            if !(isa(&*thee.tiers.as_ref().unwrap().items[u(tierNumber)], "IntervalTier") == isa(&*grada(tn), "IntervalTier")) { return throw("The TextGrid should have the same kind of tiers at the same positions as one you want to replace."); }
        }
        me.xmin = thee.xmin;
        me.xmax = thee.xmax;
        for inum in 1..=me.tierNavigators.at.len() as i64 {
            let tn = &mut me.tierNavigators.at[u(inum)];
            let tierNumber = tn.tierNumber;
            TextGridTierNavigator_replaceTier(tn, thee, tierNumber)?;
        }
        Ok(())
    })().context(|| format!("{}: cannot reset with {}.", messageName(me), messageName(thee)))
}
pub fn TextGridNavigator_getTierNumberFromTierNavigator(me: &TextGridNavigator, navigatorNumber: i64) -> R<i64> {
    if !(navigatorNumber > 0 && navigatorNumber <= me.tierNavigators.at.len() as i64) { return throw(format!("The context number should not exceed {}.", me.tierNavigators.at.len() as i64)); }
    Ok(me.tierNavigators.at[u(navigatorNumber)].tierNumber)
}
pub fn TextGridNavigator_modifyBeforeRange(me: &mut TextGridNavigator, tierNumber: i64, from: i64, to: i64) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_modifyBeforeRange(tn, from, to)?;
        Ok(())
    })().context(|| format!("{}: Before range not changed.", messageName(me)))
}
pub fn TextGridNavigator_modifyAfterRange(me: &mut TextGridNavigator, tierNumber: i64, from: i64, to: i64) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_modifyAfterRange(tn, from, to)?;
        Ok(())
    })().context(|| format!("{}: After range not changed.", messageName(me)))
}
pub fn TextGridNavigator_modifyMatchDomainAlignment(me: &mut TextGridNavigator, tierNumber: i64, matchDomainAlignment: kMatchDomainAlignment) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        tn.matchDomainAlignment = matchDomainAlignment;
        Ok(())
    })().context(|| format!("{}: location criterion not changed.", messageName(me)))
}
pub fn TextGridNavigator_modifyMatchDomain(me: &mut TextGridNavigator, tierNumber: i64, matchDomain: kMatchDomain) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_modifyMatchDomain(tn, matchDomain)?;
        Ok(())
    })().context(|| format!("{}: match domain not changed.", messageName(me)))
}
pub fn TextGridNavigator_modifyTopicCriterion(me: &mut TextGridNavigator, tierNumber: i64, newCriterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_modifyTopicCriterion(tn, newCriterion, matchBoolean)?;
        Ok(())
    })().context(|| format!("{}: Topic criterion not changed.", messageName(me)))
}
pub fn TextGridNavigator_modifyBeforeCriterion(me: &mut TextGridNavigator, tierNumber: i64, newCriterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_modifyBeforeCriterion(tn, newCriterion, matchBoolean)?;
        Ok(())
    })().context(|| format!("{}: Before criterion not changed.", messageName(me)))
}
pub fn TextGridNavigator_modifyAfterCriterion(me: &mut TextGridNavigator, tierNumber: i64, newCriterion: kMelder_string, matchBoolean: kMatchBoolean) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_modifyAfterCriterion(tn, newCriterion, matchBoolean)?;
        Ok(())
    })().context(|| format!("{}: After criterion not changed.", messageName(me)))
}
pub fn TextGridNavigator_modifyCombinationCriterion(me: &mut TextGridNavigator, tierNumber: i64, newCriterion: kContext_combination, excludeTopicMatch: bool) -> R<()> {
    (|| -> R<()> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &mut me.tierNavigators.at[u(navigatorNumber)];
        TextGridTierNavigator_modifyUseCriterion(tn, newCriterion, excludeTopicMatch)?;
        Ok(())
    })().context(|| format!("{}: Use criterion not changed.", messageName(me)))
}
pub fn TextGridNavigator_getNumberOfMatchesForTier(me: &mut TextGridNavigator, tierNumber: i64) -> R<i64> {
    (|| -> R<i64> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &me.tierNavigators.at[u(navigatorNumber)];
        let numberOfMatches = TextGridTierNavigator_getNumberOfMatches(tn)?;
        Ok(numberOfMatches)
    })().context(|| format!("{}: number of matches for tier not counted.", messageName(me)))
}
pub fn TextGridNavigator_getNumberOfMatches(me: &mut TextGridNavigator) -> R<i64> {
    (|| -> R<i64> {
        let tn = &me.tierNavigators.at[u(1)];
        let mut numberOfMatches = 0;
        let talla = TextGridTierNavigator_v_getSize(tn);
        for index in 1..=talla {
            if TextGridNavigator_isMatch(me, index, None, None)? {
                numberOfMatches += 1;
            }
        }
        Ok(numberOfMatches)
    })().context(|| format!("{}: number of matches not counted.", messageName(me)))
}
pub fn TextGridNavigator_getNumberOfTopicMatches(me: &mut TextGridNavigator, tierNumber: i64) -> R<i64> {
    (|| -> R<i64> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &me.tierNavigators.at[u(navigatorNumber)];
        Ok(TextGridTierNavigator_getNumberOfTopicMatches(tn)?)
    })().context(|| format!("{}: number of Topic matches not counted.", messageName(me)))
}
pub fn TextGridNavigator_getNumberOfBeforeMatches(me: &mut TextGridNavigator, tierNumber: i64) -> R<i64> {
    (|| -> R<i64> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &me.tierNavigators.at[u(navigatorNumber)];
        Ok(TextGridTierNavigator_getNumberOfBeforeMatches(tn)?)
    })().context(|| format!("{}: number of Before matches not counted.", messageName(me)))
}
pub fn TextGridNavigator_getNumberOfAfterMatches(me: &mut TextGridNavigator, tierNumber: i64) -> R<i64> {
    (|| -> R<i64> {
        let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
        let tn = &me.tierNavigators.at[u(navigatorNumber)];
        Ok(TextGridTierNavigator_getNumberOfAfterMatches(tn)?)
    })().context(|| format!("{}: number of After matches not counted.", messageName(me)))
}
pub fn TextGridNavigator_isMatch(me: &mut TextGridNavigator, topicIndex: i64, mut out_beforeIndex: Option<&mut i64>, mut out_afterIndex: Option<&mut i64>) -> R<bool> {
    let tn = &me.tierNavigators.at[u(1)];
    let mut beforeIndex = 0;
    let mut afterIndex = 0;
    if !TextGridTierNavigator_isMatch(tn, topicIndex, Some(&mut beforeIndex), Some(&mut afterIndex))? {
        return Ok(false);
    }
    if me.tierNavigators.at.len() as i64 == 1 {
        if let Some(out_beforeIndex) = out_beforeIndex.as_deref_mut() {
            *out_beforeIndex = beforeIndex;
        }
        if let Some(out_afterIndex) = out_afterIndex.as_deref_mut() {
            *out_afterIndex = afterIndex;
        }
        return Ok(true);
    }
    let mut startTime = 0.0;
    let mut endTime = 0.0;
    TextGridTierNavigator_getMatchDomain(tn, tn.matchDomain, topicIndex, beforeIndex, afterIndex, Some(&mut startTime), Some(&mut endTime));
    let midTime = 0.5 * (TextGridTierNavigator_v_getStartTime(tn, topicIndex) + TextGridTierNavigator_v_getEndTime(tn, topicIndex));
    for inum in 2..=me.tierNavigators.at.len() as i64 {
        let tni = &mut me.tierNavigators.at[u(inum)];
        let referenceIndex = TextGridTierNavigator_v_timeToIndex(tni, midTime);
        let tierSize = TextGridTierNavigator_v_getSize(tni);
        let mut beforeIndex_sub = 0;
        let mut afterIndex_sub = 0;
        let mut startTime_sub = 0.0;
        let mut endTime_sub = 0.0;
        tni.currentTopicIndex = 0;
        let startIndex = 1;
        let endIndex = tierSize;
        let matchDomainAlignment = tni.matchDomainAlignment;
        let matchDomain = tni.matchDomain;
        if matchDomainAlignment == kMatchDomainAlignment::IS_ANYWHERE {
            for index in startIndex..=endIndex {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    tni.currentTopicIndex = index;
                    break;
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::IS_BEFORE {
            for index in (startIndex..=referenceIndex).rev() {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    TextGridTierNavigator_getMatchDomain(tni, matchDomain, index, beforeIndex_sub, afterIndex_sub, None, Some(&mut endTime_sub));
                    if endTime_sub <= startTime {
                        tni.currentTopicIndex = index;
                        break;
                    }
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::TOUCHES_BEFORE {
            for index in (startIndex..=referenceIndex).rev() {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    TextGridTierNavigator_getMatchDomain(tni, matchDomain, index, beforeIndex_sub, afterIndex_sub, None, Some(&mut endTime_sub));
                    if endTime_sub == startTime {
                        tni.currentTopicIndex = index;
                        break;
                    } else if endTime_sub < startTime {
                        break;
                    }
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::OVERLAPS_BEFORE {
            for index in (startIndex..=referenceIndex).rev() {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    TextGridTierNavigator_getMatchDomain(tni, matchDomain, index, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), Some(&mut endTime_sub));
                    if startTime_sub < startTime && endTime_sub <= endTime {
                        tni.currentTopicIndex = index;
                        break;
                    } else if endTime_sub < startTime {
                        break;
                    }
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::IS_INSIDE {
            if TextGridTierNavigator_isMatch(tni, referenceIndex, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                TextGridTierNavigator_getMatchDomain(tni, matchDomain, referenceIndex, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), Some(&mut endTime_sub));
                if startTime_sub >= startTime && endTime_sub <= endTime {
                    tni.currentTopicIndex = referenceIndex;
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::OVERLAPS_AFTER {
            for index in referenceIndex..=endIndex {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    TextGridTierNavigator_getMatchDomain(tni, matchDomain, index, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), Some(&mut endTime_sub));
                    if startTime_sub >= startTime && endTime_sub > endTime {
                        tni.currentTopicIndex = index;
                        break;
                    } else if startTime_sub >= endTime {
                        break;
                    }
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::TOUCHES_AFTER {
            for index in referenceIndex..=endIndex {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    TextGridTierNavigator_getMatchDomain(tni, matchDomain, index, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), None);
                    if startTime_sub == endTime {
                        tni.currentTopicIndex = index;
                        break;
                    } else if startTime_sub > endTime {
                        break;
                    }
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::IS_AFTER {
            for index in referenceIndex..=endIndex {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    TextGridTierNavigator_getMatchDomain(tni, matchDomain, index, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), None);
                    if startTime_sub >= endTime {
                        tni.currentTopicIndex = index;
                        break;
                    }
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::OVERLAPS_BEFORE_AND_AFTER {
            if TextGridTierNavigator_isMatch(tni, referenceIndex, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                TextGridTierNavigator_getMatchDomain(tni, matchDomain, referenceIndex, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), Some(&mut endTime_sub));
                if startTime_sub <= startTime && endTime_sub >= endTime {
                    tni.currentTopicIndex = referenceIndex;
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::TOUCHES_BEFORE_AND_AFTER {
            if TextGridTierNavigator_isMatch(tni, referenceIndex, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                TextGridTierNavigator_getMatchDomain(tni, matchDomain, referenceIndex, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), Some(&mut endTime_sub));
                if startTime_sub == startTime && endTime_sub == endTime {
                    tni.currentTopicIndex = referenceIndex;
                }
            }
        } else if matchDomainAlignment == kMatchDomainAlignment::IS_OUTSIDE {
            for index in startIndex..=endIndex {
                if TextGridTierNavigator_isMatch(tni, index, Some(&mut beforeIndex_sub), Some(&mut afterIndex_sub))? {
                    TextGridTierNavigator_getMatchDomain(tni, matchDomain, index, beforeIndex_sub, afterIndex_sub, Some(&mut startTime_sub), Some(&mut endTime_sub));
                    if endTime_sub <= startTime || startTime_sub >= endTime {
                        tni.currentTopicIndex = index;
                        break;
                    }
                }
            }
        }
        if tni.currentTopicIndex == 0 {
            return Ok(false);
        }
    }
    if let Some(out_beforeIndex) = out_beforeIndex.as_deref_mut() {
        *out_beforeIndex = beforeIndex;
    }
    if let Some(out_afterIndex) = out_afterIndex.as_deref_mut() {
        *out_afterIndex = afterIndex;
    }
    Ok(true)
}
pub fn TextGridNavigator_timeToLowIndex(me: &mut TextGridNavigator, time: f64) -> i64 {
    let tn = &mut me.tierNavigators.at[u(1)];
    tn.currentTopicIndex = TextGridTierNavigator_v_timeToLowIndex(tn, time);
    tn.currentTopicIndex
}
pub fn TextGridNavigator_timeToIndex(me: &mut TextGridNavigator, time: f64) -> i64 {
    let tn = &mut me.tierNavigators.at[u(1)];
    tn.currentTopicIndex = TextGridTierNavigator_v_timeToIndex(tn, time);
    tn.currentTopicIndex
}
pub fn TextGridNavigator_timeToHighIndex(me: &mut TextGridNavigator, time: f64) -> i64 {
    let tn = &mut me.tierNavigators.at[u(1)];
    tn.currentTopicIndex = TextGridTierNavigator_v_timeToHighIndex(tn, time);
    tn.currentTopicIndex
}
pub fn TextGridNavigator_findNext(me: &mut TextGridNavigator) -> R<i64> {
    let tn = &mut me.tierNavigators.at[u(1)];
    let currentTopicIndex = tn.currentTopicIndex;
    let size = TextGridTierNavigator_v_getSize(tn);
    for index in currentTopicIndex + 1..=size {
        if TextGridNavigator_isMatch(me, index, None, None)? {
            me.tierNavigators.at[0].currentTopicIndex = index;
            return Ok(index);
        }
    }
    me.tierNavigators.at[0].currentTopicIndex = size + 1;
    Ok(size + 1)
}
pub fn TextGridNavigator_findNextAfterTime(me: &mut TextGridNavigator, time: f64) -> R<i64> {
    TextGridNavigator_timeToIndex(me, time);
    Ok(TextGridNavigator_findNext(me)?)
}
pub fn TextGridNavigator_findPrevious(me: &mut TextGridNavigator) -> R<i64> {
    let tn = &mut me.tierNavigators.at[u(1)];
    let currentTopicIndex = tn.currentTopicIndex;
    for index in (0 + 1..=currentTopicIndex - 1).rev() {
        if TextGridNavigator_isMatch(me, index, None, None)? {
            me.tierNavigators.at[0].currentTopicIndex = index;
            return Ok(index);
        }
    }
    me.tierNavigators.at[0].currentTopicIndex = 0;
    Ok(0)
}
pub fn TextGridNavigator_findPreviousBeforeTime(me: &mut TextGridNavigator, time: f64) -> R<i64> {
    TextGridNavigator_timeToIndex(me, time);
    Ok(TextGridNavigator_findPrevious(me)?)
}
pub fn TextGridNavigator_getStartTime(me: &mut TextGridNavigator, tierNumber: i64, where_: kContext_where) -> R<f64> {
    let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
    let tn = &me.tierNavigators.at[u(navigatorNumber)];
    let index = TextGridTierNavigator_getIndex(tn, where_)?;
    Ok(TextGridTierNavigator_v_getStartTime(tn, index))
}
pub fn TextGridNavigator_getLabel(me: &mut TextGridNavigator, tierNumber: i64, where_: kContext_where) -> R<String> {
    let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
    let tn = &me.tierNavigators.at[u(navigatorNumber)];
    let index = TextGridTierNavigator_getIndex(tn, where_)?;
    Ok(TextGridTierNavigator_v_getLabel(tn, index))
}
pub fn TextGridNavigator_getEndTime(me: &mut TextGridNavigator, tierNumber: i64, where_: kContext_where) -> R<f64> {
    let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
    let tn = &me.tierNavigators.at[u(navigatorNumber)];
    let index = TextGridTierNavigator_getIndex(tn, where_)?;
    Ok(TextGridTierNavigator_v_getEndTime(tn, index))
}
pub fn TextGridNavigator_getIndex(me: &mut TextGridNavigator, tierNumber: i64, where_: kContext_where) -> R<i64> {
    let navigatorNumber = TextGridNavigator_checkNavigatorNumberFromTierNumber(me, tierNumber)?;
    let tn = &me.tierNavigators.at[u(navigatorNumber)];
    let index = TextGridTierNavigator_getIndex(tn, where_)?;
    Ok(index)
}
pub fn TextGridNavigator_listIndices(me: &mut TextGridNavigator, where_: kContext_where) -> R<Vec<i64>> {
    (|| -> R<Vec<i64>> {
        let tn = &me.tierNavigators.at[u(1)];
        let mut indices: Vec<i64> = Default::default();
        let talla = TextGridTierNavigator_v_getSize(tn);
        for index in 1..=talla {
            let mut beforeIndex = 0;
            let mut afterIndex = 0;
            if TextGridNavigator_isMatch(me, index, Some(&mut beforeIndex), Some(&mut afterIndex))? {
                let iwhere = (if where_ == kContext_where::TOPIC { index } else { if where_ == kContext_where::BEFORE { beforeIndex } else { afterIndex } });
                indices.push(iwhere);
            }
        }
        Ok(indices)
    })().context(|| format!("{}: could not list indices.", messageName(me)))
}
pub fn TextGridNavigator_listStartTimes(me: &mut TextGridNavigator, where_: kContext_where) -> R<Vec<f64>> {
    (|| -> R<Vec<f64>> {
        let indices = TextGridNavigator_listIndices(me, where_)?;
        let mut startTimes = vec![0.0; (indices.len() as i64) as usize];
        let tn = &me.tierNavigators.at[u(1)];
        for i in 1..=indices.len() as i64 {
            startTimes[u(i)] = TextGridTierNavigator_v_getStartTime(tn, indices[u(i)]);
        }
        Ok(startTimes)
    })().context(|| format!("{}: could not list indices.", messageName(me)))
}
pub fn TextGridNavigator_listEndTimes(me: &mut TextGridNavigator, where_: kContext_where) -> R<Vec<f64>> {
    (|| -> R<Vec<f64>> {
        let indices = TextGridNavigator_listIndices(me, where_)?;
        let mut endTimes = vec![0.0; (indices.len() as i64) as usize];
        let tn = &me.tierNavigators.at[u(1)];
        for i in 1..=indices.len() as i64 {
            endTimes[u(i)] = TextGridTierNavigator_v_getEndTime(tn, indices[u(i)]);
        }
        Ok(endTimes)
    })().context(|| format!("{}: could not list indices.", messageName(me)))
}
pub fn TextGridNavigator_listLabels(me: &mut TextGridNavigator, where_: kContext_where) -> R<Vec<Option<String>>> {
    (|| -> R<Vec<Option<String>>> {
        let indices = TextGridNavigator_listIndices(me, where_)?;
        let mut labels = vec![None; (indices.len() as i64) as usize];
        let tn = &me.tierNavigators.at[u(1)];
        for i in 1..=indices.len() as i64 {
            labels[u(i)] = Some(TextGridTierNavigator_v_getLabel(tn, indices[u(i)]));
        }
        Ok(labels)
    })().context(|| format!("{}: could not list indices.", messageName(me)))
}
pub fn TextGridNavigator_listDomains(me: &mut TextGridNavigator, matchDomain: kMatchDomain) -> R<MAT> {
    (|| -> R<MAT> {
        let topicIndices = TextGridNavigator_listIndices(me, kContext_where::TOPIC)?;
        let beforeIndices = TextGridNavigator_listIndices(me, kContext_where::BEFORE)?;
        let afterIndices = TextGridNavigator_listIndices(me, kContext_where::AFTER)?;
        let tn = &me.tierNavigators.at[u(1)];
        let mut domains = MAT::zero((topicIndices.len() as i64) as usize, (2) as usize);
        for i in 1..=topicIndices.len() as i64 {
            let mut startTime = 0.0;
            let mut endTime = 0.0;
            TextGridTierNavigator_getMatchDomain(tn, matchDomain, topicIndices[u(i)], beforeIndices[u(i)], afterIndices[u(i)], Some(&mut startTime), Some(&mut endTime));
            domains[p(i, 1)] = startTime;
            domains[p(i, 2)] = endTime;
        }
        Ok(domains)
    })().context(|| format!("{}: could not list indices.", messageName(me)))
}
