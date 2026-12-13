//! Query-local inspection of the evaluator in unit tests. This module and
//! the arguments to `observe!` are absent from library builds.
use std::cell::RefCell;
use std::fmt::{Arguments, Write};

thread_local! {
    static LOG: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub(crate) fn record(line: Arguments<'_>) {
    LOG.with_borrow_mut(|log| {
        if let Some(out) = log {
            let _ = writeln!(out, "{line}");
        }
    });
}

/// Restore the previous observer even on an unwind or a nested query.
pub(crate) fn capture<T>(query: impl FnOnce() -> T) -> (T, String) {
    struct Restore(Option<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            LOG.set(self.0.take());
        }
    }
    let _previous = Restore(LOG.replace(Some(String::new())));
    (query(), LOG.take().unwrap_or_default())
}
