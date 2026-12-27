use std::cell::Cell;

thread_local! {
    static NOW: Cell<i64> = const { Cell::new(0) };
    static AHEAD: Cell<i64> = const { Cell::new(0) };
}

pub fn set(now: i64, ahead: i64) {
    NOW.with(|cell| cell.set(now));
    AHEAD.with(|cell| cell.set(ahead));
}

pub fn now() -> i64 {
    NOW.with(Cell::get)
}

pub fn ahead() -> i64 {
    AHEAD.with(Cell::get)
}
