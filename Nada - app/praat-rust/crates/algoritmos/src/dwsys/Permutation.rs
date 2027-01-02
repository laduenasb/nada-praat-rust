// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Permutation.cpp (David Weenink 2005-2025). Sin el dibujo.
use super::PermutationInversionCounter::*;
use crate::comun::*;
use crate::opciones;
use praat_numeros::*;
use praat_objetos::clases::Permutation;

opciones!(kStrings_sorting, NUMBER_AWARE, 1 NONE "None", 2 ALPHABETICAL "Alphabetical", 3 NUMBER_AWARE "Number-aware");

fn Permutation_checkRange(me: &Permutation, from: &mut integer, to: &mut integer) -> R<integer> {
    let n = me.numberOfElements;
    if *from == 0 { *from = 1 }
    if *to == 0 { *to = n }
    require(*from > 0 && *from <= n && *to > 0 && *to <= n, || format!("Range should be in [1, {n}]."))?;
    Ok(*to - *from + 1)
}
pub fn Permutation_checkInvariant(me: &Permutation) -> R<()> {
    let n = me.numberOfElements;
    let (a, z) = (me.p.iter().min().copied().unwrap_or(0), me.p.iter().max().copied().unwrap_or(0));
    require(a == 1, || format!("Your minimum number should be 1 (it is {a})."))?;
    require(z == n, || format!("Your maximum number ({z}) should not be larger than the number of elements you supplied ({n})."))?;
    let mut v = vec![0; n as usize];
    for x in &me.p { v[*x as usize - 1] += 1 }
    for (i, v) in v.iter().enumerate() { require(*v == 1, || format!("All numbers from 1 to {n} should occur exactly once, e.g. the value {} occurs {v} times.", i + 1))? }
    Ok(())
}
pub fn Permutation_create(numberOfElements: integer, identity: bool) -> Permutation {
    let mut me = Permutation::default();
    me.numberOfElements = numberOfElements;
    me.p = (1..=numberOfElements).collect();
    if !identity && numberOfElements > 1 { baraja(&mut me, 1, numberOfElements) }
    me
}
pub fn Permutation_createSimplePermutation(numbers: &[integer]) -> R<Permutation> {
    (|| {
        require(!numbers.is_empty(), || "There should be at least one element in a Permutation.".into())?;
        let mut me = Permutation_create(numbers.len() as integer, true);
        me.p = numbers.to_vec();
        Permutation_checkInvariant(&me)?;
        Ok(me)
    })().context(|| "The permutation could not be created.".into())
}
pub fn Permutation_tableJump_inline(me: &mut Permutation, jumpSize: integer, first: integer) {
    let n = me.numberOfElements;
    if jumpSize >= n || first > n { return }
    let p = me.p.clone();
    let mut index = first;
    let mut column = if first > 1 { (first - 1) % jumpSize + 1 } else { 1 };
    for x in &mut me.p {
        *x = p[index as usize - 1];
        index += jumpSize;
        if index > n { column += 1; if column > jumpSize { column = 1 } index = column; }
    }
}
pub fn Permutation_sort(me: &mut Permutation) { me.p = (1..=me.numberOfElements).collect() }
fn posiciones(me: &Permutation, i1: integer, i2: integer) -> R<()> {
    let n = me.numberOfElements;
    require(i1 > 0 && i1 <= n && i2 > 0 && i2 <= n, || format!("Positions should be within the range [1, {n}]."))
}
/// Intercambia los dos vectores. Nadie la llama en Praat, que exige (con un cierre) el mismo tamaño.
pub fn Permutations_swap(me: &mut Permutation, thee: &mut Permutation) -> R<()> {
    require(me.numberOfElements == thee.numberOfElements, || "Assertion failed: my numberOfElements == thy numberOfElements".into())?;
    std::mem::swap(&mut me.p, &mut thee.p);
    Ok(())
}
pub fn Permutation_swapPositions(me: &mut Permutation, i1: integer, i2: integer) -> R<()> {
    posiciones(me, i1, i2).context(|| format!("{}: positions not swapped.", messageName(me)))?;
    me.p.swap(i1 as usize - 1, i2 as usize - 1);
    Ok(())
}
pub fn Permutation_swapNumbers(me: &mut Permutation, i1: integer, i2: integer) -> R<()> {
    posiciones(me, i1, i2).context(|| format!("{}: numbers not swapped.", messageName(me)))?;
    for x in &mut me.p { if *x == i1 { *x = i2 } else if *x == i2 { *x = i1 } }
    Ok(())
}
pub fn Permutation_swapBlocks(me: &mut Permutation, from: integer, to: integer, blockSize: integer) -> R<()> {
    let n = me.numberOfElements;
    (|| {
        require(blockSize > 0 && blockSize <= n / 2, || format!("The block size should be in the [1, {}] range.", n / 2))?;
        require(from > 0 && to > 0 && from + blockSize <= n && to + blockSize <= n, || format!("Start and finish positions of the two blocks should be in the [1,{n}] range."))
    })().context(|| format!("{}: blocks not swapped.", messageName(me)))?;
    if from != to { for i in 0..blockSize { me.p.swap((from + i) as usize - 1, (to + i) as usize - 1) } }
    Ok(())
}
pub fn Permutation_permutePartByOther(me: &Permutation, startPosition: integer, other: &Permutation) -> R<Permutation> {
    let n = me.numberOfElements;
    require(startPosition > 0 && startPosition <= n, || format!("The start position should be in the range from 1 to {n}."))?;
    require(startPosition + other.numberOfElements - 1 <= n, || format!("Start at position {startPosition} requires the permuter to have maximally {} elements, however it has {} elements. ", n - startPosition + 1, other.numberOfElements))?;
    let mut thee = copia(me);
    for (i, o) in other.p.iter().enumerate() { thee.p[startPosition as usize - 1 + i] = me.p[(startPosition + o) as usize - 2] }
    Ok(thee)
}
fn baraja(me: &mut Permutation, from: integer, to: integer) { for i in from..to { me.p.swap(i as usize - 1, NUMrandomInteger(from, to) as usize - 1) } }
pub fn Permutation_permuteRandomly_inplace(me: &mut Permutation, mut from: integer, mut to: integer) -> R<()> {
    let n = Permutation_checkRange(me, &mut from, &mut to).context(|| format!("{}: not permuted randomly.", messageName(me)))?;
    if n != 1 { baraja(me, from, to) }
    Ok(())
}
pub fn Permutation_permuteRandomly(me: &Permutation, from: integer, to: integer) -> R<Permutation> {
    let mut thee = copia(me);
    Permutation_permuteRandomly_inplace(&mut thee, from, to).context(|| format!("{}: not permuted.", messageName(me)))?;
    Ok(thee)
}
pub fn Permutation_rotate(me: &Permutation, mut from: integer, mut to: integer, step: integer) -> R<Permutation> {
    let n = Permutation_checkRange(me, &mut from, &mut to).context(|| format!("{}: not rotated.", messageName(me)))?;
    let mut thee = copia(me);
    if n < 1 { return Ok(thee) }
    let step = (step - 1) % n + 1;
    for i in from..=to {
        let mut k = i + step;
        if k > to { k -= n }
        if k < from { k += n }
        thee.p[k as usize - 1] = me.p[i as usize - 1];
    }
    Ok(thee)
}
pub fn Permutation_swapOneFromRange(me: &mut Permutation, mut from: integer, mut to: integer, pos: integer, forbidsame: bool) -> R<()> {
    let newpos = (|| {
        let n = Permutation_checkRange(me, &mut from, &mut to)?;
        // Praat no comprueba la posición.
        require(pos > 0 && pos <= me.numberOfElements, || format!("The position should be in [1, {}].", me.numberOfElements))?;
        let mut newpos = NUMrandomInteger(from, to);
        if newpos == pos && forbidsame {
            require(n != 1, || "Impossible to satisfy \"forbid same\" constraint within the chosen range.".into())?;
            while newpos == pos { newpos = NUMrandomInteger(from, to) }
        }
        Ok(newpos)
    })().context(|| format!("{}: one from range not swapped.", messageName(me)))?;
    me.p.swap(pos as usize - 1, newpos as usize - 1);
    Ok(())
}
pub fn Permutation_permuteBlocksRandomly(me: &Permutation, mut from: integer, mut to: integer, blockSize: integer, permuteWithinBlocks: bool, noDoublets: bool) -> R<Permutation> {
    (|| {
        let n = Permutation_checkRange(me, &mut from, &mut to)?;
        if blockSize == 1 || (blockSize >= n && permuteWithinBlocks) { return Permutation_permuteRandomly(me, from, to) }
        let mut thee = copia(me);
        if blockSize >= n { return Ok(thee) }
        let (nblocks, nrest) = (n / blockSize, n % blockSize);
        require(nrest == 0, || format!("There should fit an integer number of blocks in the range.\n(The last block is only of size {nrest})."))?;
        // Praat crea aquí la identidad: los bloques no cambian de sitio.
        let pblocks = Permutation_create(nblocks, true);
        let mut first = from;
        for blocktomove in &pblocks.p {
            for j in 1..=blockSize { thee.p[(first + j) as usize - 2] = me.p[(from + (blocktomove - 1) * blockSize + j) as usize - 2] }
            if permuteWithinBlocks {
                let last = first + blockSize - 1;
                Permutation_permuteRandomly_inplace(&mut thee, first, last)?;
                // Con first = 1 Praat mira el elemento 0, que no existe.
                if noDoublets && first > 1 && thee.p[first as usize - 2] % blockSize == thee.p[first as usize - 1] % blockSize { Permutation_swapOneFromRange(&mut thee, first + 1, last, first, false)? }
            }
            first += blockSize;
        }
        Ok(thee)
    })().context(|| format!("{}: not permuted block randomly.", messageName(me)))
}
pub fn Permutation_interleave(me: &Permutation, mut from: integer, mut to: integer, blockSize: integer, offset: integer) -> R<Permutation> {
    (|| {
        require(offset < blockSize, || "Offset should be smaller than block size.".into())?;
        // Praat no lo comprueba y se saldría del vector.
        require(offset >= 0, || "Offset should not be negative.".into())?;
        let n = Permutation_checkRange(me, &mut from, &mut to)?;
        let (nblocks, nrest) = (n / blockSize, n % blockSize);
        require(nrest == 0, || format!("There should fit an integer number of blocks in the range.\n(The last block is only of size {nrest} instead of {blockSize})."))?;
        let mut thee = copia(me);
        if nblocks > 1 {
            let mut occupied = vec![false; blockSize as usize];
            let mut pos = 1 - offset;
            for i in 1..=n {
                let rblock = (i - 1) % nblocks + 1;
                pos += offset;
                if pos > blockSize { pos -= blockSize }
                if i % nblocks == 1 {
                    let mut count = blockSize;
                    while occupied[pos as usize - 1] && count > 0 { pos += 1; count -= 1; if pos > blockSize { pos -= blockSize } }
                    occupied[pos as usize - 1] = true;
                }
                thee.p[(from + i) as usize - 2] = me.p[(from - 1 + (rblock - 1) * blockSize + pos) as usize - 1];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not interleaved.", messageName(me)))
}
pub fn Permutation_getValueAtIndex(me: &Permutation, i: integer) -> integer { if i > 0 && i <= me.numberOfElements { me.p[i as usize - 1] } else { -1 } }
pub fn Permutation_getIndexAtValue(me: &Permutation, value: integer) -> integer { me.p.iter().position(|x| *x == value).map_or(-1, |i| i as integer + 1) }
pub fn Permutation_invert(me: &Permutation) -> Permutation {
    let mut thee = copia(me);
    for (i, x) in me.p.iter().enumerate() { thee.p[*x as usize - 1] = i as integer + 1 }
    thee
}
pub fn Permutation_reverse_inline(me: &mut Permutation, mut from: integer, mut to: integer) -> R<()> {
    let n = Permutation_checkRange(me, &mut from, &mut to)?;
    for i in 1..=n / 2 { me.p.swap((from + i) as usize - 2, (to - i) as usize) }
    Ok(())
}
pub fn Permutation_reverse(me: &Permutation, from: integer, to: integer) -> R<Permutation> {
    let mut thee = copia(me);
    Permutation_reverse_inline(&mut thee, from, to).context(|| format!("{}: not reversed.", messageName(me)))?;
    Ok(thee)
}
fn vecina(me: &mut Permutation, antes: fn(integer, integer) -> bool, error: &str) -> R<()> {
    let p = &mut me.p;
    let size = p.len();
    require(size > 1, || "The permutation should have more than one element.".into())?;
    let mut i = size - 2;
    while i != 0 && antes(p[i + 1], p[i]) { i -= 1 }
    require(!(i == 0 && antes(p[1], p[0])), || error.into())?;
    let mut k = i + 1;
    for j in i + 2..size { if antes(p[i], p[j]) && antes(p[j], p[k]) { k = j } }
    p.swap(i, k);
    for j in i + 1..=(size + i) / 2 { p.swap(j, size + i - j) }
    Ok(())
}
pub fn Permutation_next_inplace(me: &mut Permutation) -> R<()> { vecina(me, |a, b| a < b, "No next element.") }
pub fn Permutation_previous_inplace(me: &mut Permutation) -> R<()> { vecina(me, |a, b| a > b, "No previous element.") }
pub fn Permutations_multiply2(me: &Permutation, thee: &Permutation) -> R<Permutation> {
    require(me.numberOfElements == thee.numberOfElements, || "Number of elements should be equal.".into()).context(|| format!("{} & {} not multiplied.", messageName(me), messageName(thee)))?;
    let mut him = copia(me);
    him.p = thee.p.iter().map(|x| me.p[*x as usize - 1]).collect();
    Ok(him)
}
pub fn Permutations_multiply(me: &[&Permutation]) -> R<Permutation> {
    (|| {
        require(me.len() > 1, || "There should be at least two Permutations to multiply.".into())?;
        me[2..].iter().try_fold(Permutations_multiply2(me[0], me[1])?, |t, p| Permutations_multiply2(&t, p))
    })().context(|| "Permutations not multiplied.".into())
}
fn checkUniqueAndInInterval(vec: &[integer], maximum: integer) -> R<()> {
    let s = sort_INTVEC(vec);
    require(s[0] >= 1 && s[s.len() - 1] <= maximum, || format!("The subset numbers should  be in the interval from 1 to {maximum}."))?;
    for w in s.windows(2) { require(w[0] != w[1], || format!("All numbers in the set should be unique, number {} isn't.", w[0]))? }
    Ok(())
}
/// `Permutation_permuteVEC_inout`, `_permuteINTVEC_inout` y `_permuteSTRVEC_inout`.
pub fn Permutation_permute_inout<T: Clone>(me: &Permutation, vec: &mut [T]) -> R<()> {
    require(me.p.len() == vec.len(), || "The sizes of the vector and the Permutation should be equal.".into()).context(|| "Vector not permuted.".into())?;
    let save = vec.to_vec();
    for (v, p) in vec.iter_mut().zip(&me.p) { *v = save[*p as usize - 1].clone() }
    Ok(())
}
pub fn Permutation_permuteSubsetByOther_inout(me: &mut Permutation, subsetPositions: &[integer], other: &Permutation) -> R<()> {
    (|| {
        require(subsetPositions.len() == other.p.len(), || "The subset and the other Permutation should have the same size.".into())?;
        checkUniqueAndInInterval(subsetPositions, me.numberOfElements)
    })().context(|| format!("{}: not permuted by subset", messageName(me)))?;
    let save: Vec<integer> = subsetPositions.iter().map(|i| me.p[*i as usize - 1]).collect();
    for (i, o) in subsetPositions.iter().zip(&other.p) { me.p[*i as usize - 1] = save[*o as usize - 1] }
    Ok(())
}
/// Praat repite aquí los elementos elegidos y se sale del vector: se hace lo que dice el nombre.
pub fn Permutation_moveElementsToTheFront(me: &Permutation, subsetPositions: &[integer]) -> R<Permutation> {
    let mut thee = copia(me);
    if subsetPositions.is_empty() { return Ok(thee) }
    checkUniqueAndInInterval(subsetPositions, me.numberOfElements).context(|| format!("{}: not permuted by subset", messageName(me)))?;
    let delante: Vec<integer> = subsetPositions.iter().map(|i| me.p[*i as usize - 1]).collect();
    let detras = me.p.iter().filter(|x| !delante.contains(x)).copied();
    thee.p = delante.iter().copied().chain(detras).collect();
    Ok(thee)
}
pub fn Permutation_createAsSortingIndex(strvec: &[String], sorting: kStrings_sorting) -> Permutation {
    let mut me = Permutation_create(strvec.len() as integer, true);
    if sorting == kStrings_sorting::ALPHABETICAL { me.p = newINTVECindex_STRVEC(strvec) } else if sorting == kStrings_sorting::NUMBER_AWARE { me.p = newINTVECindex_numberAware(strvec) }
    me
}
pub fn Permutation_getNumberOfInversions(me: &Permutation) -> integer { getNumberOfInversions(me) }
pub fn Permutations_getNumberOfInversions(me: &Permutation, thee: &Permutation) -> R<integer> { Ok(getNumberOfInversions(&Permutations_multiply2(&Permutation_invert(me), thee)?)) }
fn como_MAT(v: &[(integer, integer)]) -> MAT {
    let mut m = MAT::zero(v.len(), 2);
    for (i, (a, b)) in v.iter().enumerate() { m[(i + 1, 1)] = *a.max(b) as f64; m[(i + 1, 2)] = *a.min(b) as f64; }
    m
}
pub fn Permutation_getAllInversions(me: &Permutation) -> MAT {
    let mut v: Vec<_> = getInversions(me).iter().map(|(a, b)| (*a.max(b), *a.min(b))).collect();
    v.sort();
    como_MAT(&v)
}
/// Sin inversiones, Praat se detiene; aquí sale una matriz vacía.
pub fn Permutation_getRandomInversions(me: &Permutation, numberOfRandomInversions: integer) -> MAT {
    let maximo = getNumberOfInversions(me);
    if maximo == 0 { return MAT::zero(0, 2) }
    let elegidas: Vec<integer> = (0..numberOfRandomInversions).map(|_| NUMrandomInteger(1, maximo)).collect();
    como_MAT(&getSelectedInversions(me, &sort_INTVEC(&elegidas)))
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    #[test]
    fn intercambio() {
        let (mut a, mut b) = (Permutation_createSimplePermutation(&[2, 1]).unwrap(), Permutation_create(2, true));
        Permutations_swap(&mut a, &mut b).unwrap();
        assert_eq!((a.p.clone(), b.p.clone()), (vec![1, 2], vec![2, 1]));
        assert!(Permutations_swap(&mut a, &mut Permutation_create(3, true)).is_err());
    }
}
