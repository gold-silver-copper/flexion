//! Work shared out over threads, with nested maps running inline.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Fallback when the system cannot report available parallelism.
pub const THREADS: usize = 8;

/// Worker budget, optionally overridden by `FLEXION_THREADS`.
pub fn threads() -> usize {
    std::env::var("FLEXION_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(THREADS, usize::from))
}

thread_local! { static IN_PAR: Cell<bool> = const { Cell::new(false) }; }

struct InMap(bool);

impl InMap {
    fn enter() -> Self {
        Self(IN_PAR.replace(true))
    }
}

impl Drop for InMap {
    fn drop(&mut self) {
        IN_PAR.set(self.0);
    }
}

/// `f` of every item, in the items' order, on at most [`threads()`] workers,
/// each taking the next item when it finishes one (so a run of slow items
/// doesn't hold back one thread's share). Nested maps run inline. A thread that
/// panics panics the caller, with the same payload: a lost item is an
/// error, never a shifted result.
pub fn map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = if IN_PAR.get() || items.len() <= 1 {
        1
    } else {
        threads().min(items.len())
    };
    if threads <= 1 {
        let _guard = InMap::enter();
        return items.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let seed = crate::current_seed();
    let (f, next) = (&f, &next);
    let done: Vec<Vec<(usize, R)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(move || {
                    let _guard = InMap::enter();
                    crate::with_seed(seed, || {
                        let mut out = Vec::new();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(item) = items.get(i) else {
                                return out;
                            };
                            out.push((i, f(item)));
                        }
                    })
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut all: Vec<(usize, R)> = done.into_iter().flatten().collect();
    all.sort_unstable_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_map_keeps_worker_seed_and_order() {
        let out = crate::with_seed(37, || {
            map(&[2, 1], |&i| {
                assert_eq!(crate::current_seed(), 37);
                let outer = std::thread::current().id();
                crate::with_seed(i, || {
                    map(&[3, 0], |&j| {
                        assert_eq!(std::thread::current().id(), outer);
                        (crate::current_seed(), j)
                    })
                })
            })
        });
        assert_eq!(out, [[(2, 3), (2, 0)], [(1, 3), (1, 0)]]);
    }

    #[test]
    fn small_maps_stay_on_the_caller() {
        let caller = std::thread::current().id();
        assert!(map::<(), _>(&[], |_| unreachable!()).is_empty());
        assert_eq!(map(&[()], |_| std::thread::current().id()), [caller]);
    }

    #[test]
    fn panic_keeps_payload_and_restores_guard() {
        for items in [&[1][..], &[1, 2]] {
            let err = std::panic::catch_unwind(|| {
                map(items, |&i| {
                    if i == 1 {
                        let err =
                            std::panic::catch_unwind(|| map(&[0], |_| std::panic::panic_any(42u8)));
                        assert!(IN_PAR.get());
                        std::panic::resume_unwind(err.unwrap_err());
                    }
                })
            })
            .unwrap_err();
            assert_eq!(err.downcast_ref::<u8>(), Some(&42));
            assert!(!IN_PAR.get());
        }
    }

    #[test]
    fn every_item_comes_back_in_its_place() {
        // Items of very different cost, so threads finish out of order.
        let items: Vec<u64> = (0..1000).collect();
        let out = map(&items, |&i| {
            let mut x = i;
            for _ in 0..(i % 7) * 1000 {
                x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            }
            (i, x)
        });
        assert_eq!(out.len(), items.len());
        assert!(out.iter().enumerate().all(|(at, &(i, _))| at as u64 == i));
    }
}
