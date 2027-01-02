// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/DoublyLinkedList.cpp (David Weenink 2011-2019). Los punteros a nodo de Praat son aquí índices en un
//! almacén que pueden compartir varias listas (como hacen los recortes de polígonos).

#[derive(Clone, Debug)]
pub struct DoublyLinkedNode<T> { pub next: Option<usize>, pub prev: Option<usize>, pub data: T }
#[derive(Clone, Copy, Debug, Default)]
pub struct DoublyLinkedList { pub numberOfNodes: i64, pub front: Option<usize>, pub back: Option<usize> }
pub type Nodos<T> = Vec<DoublyLinkedNode<T>>;

pub fn DoublyLinkedNode_create<T>(nodos: &mut Nodos<T>, data: T) -> usize { nodos.push(DoublyLinkedNode { next: None, prev: None, data }); nodos.len() - 1 }
pub fn DoublyLinkedList_create() -> DoublyLinkedList { DoublyLinkedList::default() }

pub fn DoublyLinkedList_addFront<T>(nodos: &mut Nodos<T>, me: &mut DoublyLinkedList, node: usize) {
    match me.front {
        Some(front) => DoublyLinkedList_addBefore(nodos, me, front, node),
        None => { me.front = Some(node); me.back = Some(node); nodos[node].next = None; nodos[node].prev = None; me.numberOfNodes += 1 }
    }
}
pub fn DoublyLinkedList_addBack<T>(nodos: &mut Nodos<T>, me: &mut DoublyLinkedList, node: usize) {
    match me.back { Some(back) => DoublyLinkedList_addAfter(nodos, me, back, node), None => DoublyLinkedList_addFront(nodos, me, node) }
}
pub fn DoublyLinkedList_addBefore<T>(nodos: &mut Nodos<T>, me: &mut DoublyLinkedList, pos: usize, node: usize) {
    let prev = nodos[pos].prev;
    nodos[node].prev = prev;
    nodos[node].next = Some(pos);
    match prev { None => me.front = Some(node), Some(p) => nodos[p].next = Some(node) }
    nodos[pos].prev = Some(node);
    me.numberOfNodes += 1;
}
pub fn DoublyLinkedList_addAfter<T>(nodos: &mut Nodos<T>, me: &mut DoublyLinkedList, pos: usize, node: usize) {
    let next = nodos[pos].next;
    nodos[node].prev = Some(pos);
    nodos[node].next = next;
    match next { None => me.back = Some(node), Some(n) => nodos[n].prev = Some(node) }
    nodos[pos].next = Some(node);
    me.numberOfNodes += 1;
}
/// El nodo queda fuera de la lista. Quitando el único que hay, Praat se cierra; aquí la lista queda vacía.
pub fn DoublyLinkedList_remove<T>(nodos: &mut Nodos<T>, me: &mut DoublyLinkedList, node: usize) {
    if me.numberOfNodes == 0 { return }
    if me.front == Some(node) {
        me.front = nodos[node].next;
        match me.front { Some(f) => nodos[f].prev = None, None => me.back = None }
    } else if me.back == Some(node) {
        me.back = nodos[node].prev;
        if let Some(b) = me.back { nodos[b].next = None }
    } else {
        let (p, n) = (nodos[node].prev, nodos[node].next);
        if let Some(p) = p { nodos[p].next = n }
        if let Some(n) = n { nodos[n].prev = p }
    }
    me.numberOfNodes -= 1;
}
/// `from` tiene que ir antes que `to`, y los dos estar en la lista.
pub fn DoublyLinkedList_sortPart<T>(nodos: &mut Nodos<T>, me: &mut DoublyLinkedList, from: usize, to: usize, compara: impl Fn(&T, &T) -> i32) {
    if from == to { return }
    let (from_prev, to_next) = (nodos[from].prev, nodos[to].next);
    let (my_front, my_back) = (me.front, me.back);
    nodos[from].prev = None;
    nodos[to].next = None;
    me.front = Some(from);
    me.back = Some(to);
    DoublyLinkedList_sort(nodos, me, compara);
    let (Some(front), Some(back)) = (me.front, me.back) else { return };
    nodos[front].prev = from_prev;
    if let Some(p) = from_prev { nodos[p].next = Some(front) }
    nodos[back].next = to_next;
    if let Some(n) = to_next { nodos[n].prev = Some(back) }
    if my_front != Some(from) { me.front = my_front }
    if my_back != Some(to) { me.back = my_back }
}
/// Ordenación por mezcla sin memoria aparte (estable).
pub fn DoublyLinkedList_sort<T>(nodos: &mut Nodos<T>, me: &mut DoublyLinkedList, compara: impl Fn(&T, &T) -> i32) {
    if me.front.is_none() { return }   // Praat se cierra con una lista vacía
    let mut increment: i64 = 1;
    let mut front = me.front;
    let mut back;
    loop {
        let mut node1 = front;
        front = None;
        back = None;
        let mut numberOfMerges = 0;
        while let Some(inicio) = node1 {
            let mut node2 = Some(inicio);
            let mut node1size = 0;
            numberOfMerges += 1;
            for _ in 1..=increment {
                node1size += 1;
                node2 = node2.and_then(|n| nodos[n].next);
                if node2.is_none() { break }
            }
            let mut node2size = increment;
            while node1size > 0 || (node2size > 0 && node2.is_some()) {
                let dos = if node1size == 0 { true } else if node2size == 0 { false } else {
                    match (node1, node2) { (Some(a), Some(b)) => compara(&nodos[a].data, &nodos[b].data) > 0, _ => false }
                };
                let node = if dos {
                    node2size -= 1;
                    let n = node2.unwrap();
                    node2 = nodos[n].next;
                    n
                } else {
                    node1size -= 1;
                    let n = node1.unwrap();
                    node1 = nodos[n].next;
                    n
                };
                match back { Some(b) => { let b: usize = b; nodos[b].next = Some(node) } None => front = Some(node) }
                nodos[node].prev = back;
                back = Some(node);
            }
            node1 = node2;
        }
        if let Some(b) = back { nodos[b].next = None }
        if numberOfMerges <= 1 { break }
        increment *= 2;
    }
    me.front = front;
    me.back = back;
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn lista(v: &[i32]) -> (Nodos<(i32, usize)>, DoublyLinkedList) {
        let (mut n, mut l) = (Nodos::new(), DoublyLinkedList_create());
        for (i, x) in v.iter().enumerate() { let k = DoublyLinkedNode_create(&mut n, (*x, i)); DoublyLinkedList_addBack(&mut n, &mut l, k) }
        (n, l)
    }
    fn recorre(n: &Nodos<(i32, usize)>, l: &DoublyLinkedList) -> Vec<(i32, usize)> {
        let (mut v, mut a) = (vec![], l.front);
        while let Some(k) = a { v.push(n[k].data); a = n[k].next }
        let (mut w, mut a) = (vec![], l.back);
        while let Some(k) = a { w.push(n[k].data); a = n[k].prev }
        w.reverse();
        assert_eq!(v, w);
        v
    }
    fn cmp(a: &(i32, usize), b: &(i32, usize)) -> i32 { (a.0 - b.0).signum() }
    #[test]
    fn ordena_estable_entero_y_por_partes() {
        for tam in 1..40 {
            let v: Vec<i32> = (0..tam).map(|i| (i * 7 + 3) % 5).collect();
            let (mut n, mut l) = lista(&v);
            DoublyLinkedList_sort(&mut n, &mut l, cmp);
            let mut e: Vec<(i32, usize)> = v.iter().copied().zip(0..).collect();
            e.sort_by_key(|x| x.0);
            assert_eq!(recorre(&n, &l), e);
        }
        let (mut n, mut l) = lista(&[9, 5, 4, 3, 1]);
        DoublyLinkedList_sortPart(&mut n, &mut l, 1, 3, cmp);
        assert_eq!(recorre(&n, &l).iter().map(|x| x.0).collect::<Vec<_>>(), [9, 3, 4, 5, 1]);
        DoublyLinkedList_sortPart(&mut n, &mut l, 0, 4, cmp);
        assert_eq!(recorre(&n, &l).iter().map(|x| x.0).collect::<Vec<_>>(), [1, 3, 4, 5, 9]);
        let f = l.front.unwrap();
        DoublyLinkedList_remove(&mut n, &mut l, f);
        let b = l.back.unwrap();
        DoublyLinkedList_remove(&mut n, &mut l, b);
        DoublyLinkedList_remove(&mut n, &mut l, 2);
        assert_eq!(recorre(&n, &l).iter().map(|x| x.0).collect::<Vec<_>>(), [3, 5]);
        assert_eq!(l.numberOfNodes, 2);
    }
}
