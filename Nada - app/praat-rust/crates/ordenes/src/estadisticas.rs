// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/praat_statistics.cpp (Paul Boersma, David Weenink).
use std::cell::RefCell;

#[derive(Clone, Default)]
pub struct Statistics {
    pub batchSessions: i64,
    pub interactiveSessions: i64,
    pub memory: f64,
    pub dateOfFirstSession: String,
}

thread_local! {
    static STATS: RefCell<Option<Statistics>> = const { RefCell::new(None) };
}

pub fn praat_statistics_prefsChanged(mut stats: Statistics, batch: bool) {
    if stats.dateOfFirstSession.is_empty() {
        stats.dateOfFirstSession = praat_numeros::date_STR().trim_end().to_owned();
    }
    let count = if batch { &mut stats.batchSessions } else { &mut stats.interactiveSessions };
    *count = count.saturating_add(1);
    STATS.with(|s| *s.borrow_mut() = Some(stats));
}

pub fn statistics() -> Option<Statistics> {
    STATS.with(|s| s.borrow().clone())
}

pub fn praat_statistics_exit() {
    if let Some(h) = praat_melder::alloc::history() {
        STATS.with(|s| {
            if let Some(stats) = s.borrow_mut().as_mut() {
                stats.memory += h.bytes as f64;
            }
        });
    }
}
