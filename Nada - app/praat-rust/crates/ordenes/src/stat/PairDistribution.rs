// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/PairDistribution.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn PairProbability_create(string1: &str, string2: &str, weight: f64) -> PairProbability {
    let mut me = PairProbability::default();
    me.string1 = Some(string1.to_string());
    me.string2 = Some(string2.to_string());
    me.weight = weight;
    me
}
pub fn PairDistribution_create() -> R<PairDistribution> {
    (|| -> R<PairDistribution> {
        let me = PairDistribution::default();
        Ok(me)
    })().context(|| "PairDistribution not created.".into())
}
pub fn PairProbability_compare(me: &PairProbability, thee: &PairProbability) -> i64 {
    str32cmp(s(&me.string1), s(&thee.string1)) as i64
}
pub fn PairDistribution_checkSpecifiedPairNumber(me: &PairDistribution, pairNumber: i64) -> R<()> {
    if pairNumber < 1 {
        return throw(format!("{}: the specified pair number is {}, but should be at least 1.", messageName(me), pairNumber));
    }
    if pairNumber > me.pairs.at.len() as i64 {
        return throw(format!("{}: the specified pair number is {}, but should be at most my number of pairs ({}).", messageName(me), pairNumber, me.pairs.at.len() as i64));
    }
    Ok(())
}
pub fn PairDistribution_getString1(me: &PairDistribution, pairNumber: i64) -> R<&str> {
    (|| -> R<&str> {
        PairDistribution_checkSpecifiedPairNumber(me, pairNumber)?;
        let prob = &me.pairs.at[u(pairNumber)];
        Ok(s(&prob.string1))
    })().context(|| format!("{}: string1 not retrieved.", messageName(me)))
}
pub fn PairDistribution_getString2(me: &PairDistribution, pairNumber: i64) -> R<&str> {
    (|| -> R<&str> {
        PairDistribution_checkSpecifiedPairNumber(me, pairNumber)?;
        let prob = &me.pairs.at[u(pairNumber)];
        Ok(s(&prob.string2))
    })().context(|| format!("{}: string2 not retrieved.", messageName(me)))
}
pub fn PairDistribution_getWeight(me: &PairDistribution, pairNumber: i64) -> R<f64> {
    (|| -> R<f64> {
        PairDistribution_checkSpecifiedPairNumber(me, pairNumber)?;
        let prob = &me.pairs.at[u(pairNumber)];
        Ok(prob.weight)
    })().context(|| format!("{}: weight not retrieved.", messageName(me)))
}
pub fn PairDistribution_setWeight(me: &mut PairDistribution, pairNumber: i64, newWeight: f64) -> R<()> {
    (|| -> R<()> {
        PairDistribution_checkSpecifiedPairNumber(me, pairNumber)?;
        let prob = &mut me.pairs.at[u(pairNumber)];
        prob.weight = newWeight;
        Ok(())
    })().context(|| format!("{}: weight not changed.", messageName(me)))
}
pub fn PairDistribution_add(me: &mut PairDistribution, string1: &str, string2: &str, weight: f64) {
    let pair = PairProbability_create(string1, string2, weight);
    me.pairs.at.push(pair);
}
pub fn PairDistribution_removeZeroWeights(me: &mut PairDistribution) {
    for ipair in (0 + 1..=me.pairs.at.len() as i64).rev() {
        let prob = &me.pairs.at[u(ipair)];
        if prob.weight <= 0.0 {
            me.pairs.at.remove(u(ipair));
        }
    }
}
pub fn PairDistribution_swapInputsAndOutputs(me: &mut PairDistribution) {
    for ipair in (0 + 1..=me.pairs.at.len() as i64).rev() {
        let prob = &mut me.pairs.at[u(ipair)];
        std::mem::swap(&mut prob.string1, &mut prob.string2);
    }
}
pub fn PairDistributions_getTotalWeight_checkPositive(me: &PairDistribution) -> R<f64> {
    let mut totalWeight = Largo::from(0.0);
    for ipair in 1..=me.pairs.at.len() as i64 {
        let prob = &me.pairs.at[u(ipair)];
        totalWeight += Largo::from(prob.weight);
    }
    if !(totalWeight > 0.0) { return throw(format!("{}: the total probability weight is {} but should be greater than zero for this operation.", messageName(me), ftoa::half(totalWeight.f64()))); }
    Ok(totalWeight.f64())
}
pub fn PairDistribution_to_Stringses(me: &PairDistribution, nout: i64, strings1_out: &mut Strings, strings2_out: &mut Strings) -> R<()> {
    (|| -> R<()> {
        let nin = me.pairs.at.len() as i64;
        if nin < 1 {
            return throw("No candidates.");
        }
        if nout < 1 {
            return throw("Number of generated string pairs should be positive.");
        }
        let total = PairDistributions_getTotalWeight_checkPositive(me)?;
        let mut strings1 = Strings::default();
        strings1.numberOfStrings = nout;
        strings1.strings = vec![None; (nout) as usize];
        let mut strings2 = Strings::default();
        strings2.numberOfStrings = nout;
        strings2.strings = vec![None; (nout) as usize];
        for iout in 1..=nout {
            let mut iin = 0;
            loop {
                let rand = NUMrandomUniform(0.0, total);
                let mut sum = Largo::from(0.0);
                iin = 1;
                while iin <= nin {
                    let prob = &me.pairs.at[u(iin)];
                    sum += Largo::from(prob.weight);
                    if rand <= sum.f64() {
                        break;
                    }
                    iin += 1;
                }
                if !(iin > nin) { break }
            }
            let prob = &me.pairs.at[u(iin)];
            if prob.string1.is_none() || prob.string2.is_none() {
                return throw(format!("No string in probability pair {}.", iin));
            }
            strings1.strings[u(iout)] = prob.string1.clone();
            strings2.strings[u(iout)] = prob.string2.clone();
        }
        *strings1_out = strings1;
        *strings2_out = strings2;
        Ok(())
    })().context(|| format!("{}: generation of Stringses not performed.", messageName(me)))
}
pub fn PairDistribution_peekPair(me: &PairDistribution, out_string1: &mut String, out_string2: &mut String) -> R<()> {
    (|| -> R<()> {
        let mut total = Largo::from(0.0);
        let nin = me.pairs.at.len() as i64;
        let mut prob: &PairProbability;
        if nin < 1 {
            return throw("No candidates.");
        }
        let mut iin = 0;
        iin = 1;
        while iin <= nin {
            prob = &me.pairs.at[u(iin)];
            total += Largo::from(prob.weight);
            iin += 1;
        }
        loop {
            let rand = NUMrandomUniform(0.0, total.f64());
            let mut sum = Largo::from(0.0);
            iin = 1;
            while iin <= nin {
                prob = &me.pairs.at[u(iin)];
                sum += Largo::from(prob.weight);
                if rand <= sum.f64() {
                    break;
                }
                iin += 1;
            }
            if !(iin > nin) { break }
        }
        prob = &me.pairs.at[u(iin)];
        if prob.string1.is_none() || prob.string2.is_none() {
            return throw(format!("No string in probability pair {}.", iin));
        }
        *out_string1 = s(&prob.string1).into();
        *out_string2 = s(&prob.string2).into();
        Ok(())
    })().context(|| format!("{}: pair not peeked.", messageName(me)))
}
// REVISAR: nombre PairProbability_compare
pub fn PairDistribution_getFractionCorrect(me: &PairDistribution, which: i64) -> R<f64> {
    (|| -> R<f64> {
        let mut correct = Largo::from(0.0);
        let mut pairmin = 1;
        let mut ipair = 0;
        let mut thee = copia(me);
        Collection_sort(&mut thee.pairs.at, |a, b| PairProbability_compare(a, b) as i32);
        let total = PairDistributions_getTotalWeight_checkPositive(&thee)?;
        loop {
            let mut pairmax = pairmin;
            let firstInput = s(&thee.pairs.at[u(pairmin)].string1);
            ipair = pairmin + 1;
            while ipair <= thee.pairs.at.len() as i64 {
                let prob = &thee.pairs.at[u(ipair)];
                if !(s(&prob.string1) == firstInput) {
                    pairmax = ipair - 1;
                    break;
                }
                ipair += 1;
            }
            if ipair > thee.pairs.at.len() as i64 {
                pairmax = thee.pairs.at.len() as i64;
            }
            if which == 0 {
                let mut pmax = 0.0;
                ipair = pairmin;
                while ipair <= pairmax {
                    let prob = &thee.pairs.at[u(ipair)];
                    let mut p = prob.weight / total;
                    if p > pmax {
                        pmax = p;
                    }
                    ipair += 1;
                }
                correct += Largo::from(pmax);
            } else {
                let mut sum = Largo::from(0.0);
                let mut p2 = Largo::from(0.0);
                ipair = pairmin;
                while ipair <= pairmax {
                    let prob = &thee.pairs.at[u(ipair)];
                    let p = prob.weight / total;
                    sum += Largo::from(p);
                    p2 += Largo::from(p * p);
                    ipair += 1;
                }
                correct += p2 / sum;
            }
            pairmin = pairmax + 1;
            if !(pairmin <= thee.pairs.at.len() as i64) { break }
        }
        Ok(correct.f64())
    })().context(|| format!("{}: could not compute my fraction correct.", messageName(me)))
}
pub fn PairDistribution_getFractionCorrect_maximumLikelihood(me: &PairDistribution) -> R<f64> {
    Ok(PairDistribution_getFractionCorrect(me, 0)?)
}
pub fn PairDistribution_getFractionCorrect_probabilityMatching(me: &PairDistribution) -> R<f64> {
    Ok(PairDistribution_getFractionCorrect(me, 1)?)
}
// REVISAR: función Melder_sprint; función str32nequ; nombre PairProbability_compare
pub fn PairDistribution_Distributions_getFractionCorrect(me: &PairDistribution, dist: &Distributions, column: i64) -> R<f64> {
    (|| -> R<f64> {
        let mut correct = Largo::from(0.0);
        let mut pairmin = 1;
        
        Distributions_checkSpecifiedColumnNumberWithinRange(dist, column)?;
        let mut thee = copia(me);
        Collection_sort(&mut thee.pairs.at, |a, b| PairProbability_compare(a, b) as i32);
        let total = PairDistributions_getTotalWeight_checkPositive(&thee)?;
        loop {
            let mut pairmax = pairmin;
            let mut ipair = 0;
            let mut sum = Largo::from(0.0);
            let mut sumDist = Largo::from(0.0);
            let firstInput = s(&thee.pairs.at[u(pairmin)].string1);
            ipair = pairmin + 1;
            while ipair <= thee.pairs.at.len() as i64 {
                let prob = &thee.pairs.at[u(ipair)];
                if !(s(&prob.string1) == firstInput) {
                    pairmax = ipair - 1;
                    break;
                }
                ipair += 1;
            }
            if ipair > thee.pairs.at.len() as i64 {
                pairmax = thee.pairs.at.len() as i64;
            }
            ipair = pairmin;
            while ipair <= pairmax {
                let prob = &thee.pairs.at[u(ipair)];
                let p_ = prob.weight / total;
                let mut pout = 0.0;
                let string: String = format!("{} \\-> {}", s(&prob.string1), s(&prob.string2)).chars().take(999).collect();
                for idist in 1..=dist.numberOfRows {
                    if string == s(&dist.rowLabels[u(idist)]) {
                        pout = dist.data[p(idist, column)];
                        break;
                    }
                }
                sum += Largo::from(p_ * pout);
                ipair += 1;
            }
            let string: String = format!("{firstInput} \\-> ").chars().take(999).collect();
            
            for idist in 1..=dist.numberOfRows {
                if s(&dist.rowLabels[u(idist)]).starts_with(&*string) {
                    sumDist += Largo::from(dist.data[p(idist, column)]);
                }
            }
            if sumDist != 0.0 {
                correct += sum / sumDist;
            }
            pairmin = pairmax + 1;
            if !(pairmin <= thee.pairs.at.len() as i64) { break }
        }
        Ok(correct.f64())
    })().context(|| format!("{} & {}: could not compute our fraction correct.", messageName(me), messageName(dist)))
}
pub fn PairDistribution_to_Table(me: &PairDistribution) -> R<Table> {
    (|| -> R<Table> {
        let mut thee = Table_createWithColumnNames(me.pairs.at.len() as i64, &["string1".to_string(), "string2".to_string(), "weight".to_string()])?;
        for ipair in 1..=me.pairs.at.len() as i64 {
            let prob = &me.pairs.at[u(ipair)];
            Table_setStringValue(&mut thee, ipair, 1, s(&prob.string1))?;
            Table_setStringValue(&mut thee, ipair, 2, s(&prob.string2))?;
            Table_setNumericValue(&mut thee, ipair, 3, prob.weight)?;
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to Table.", messageName(me)))
}

