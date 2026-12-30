//! The values of the rows on screen, kept between frames.

use super::*;
use std::{collections::HashMap, rc::Rc};

/// A row's value as it was last read.
#[derive(Clone)]
pub(super) enum Value {
    Text(Rc<str>),
    Switch(Option<bool>),
    Level(Option<f32>),
}

thread_local! {
    /// The values of the rows on screen by row: a frame of a hover or a scroll must not ask the audio service, the display
    /// driver and the registry again.
    static VALUES: RefCell<HashMap<usize, Value>> = RefCell::new(HashMap::new());
}

/// Something may have changed: the next paint reads the rows' values again.
pub(crate) fn stale() {
    super::paint::forget_frame();
    VALUES.with_borrow_mut(HashMap::clear);
    security::stale();
    audio::forget();
}

pub(super) fn value(i: usize, read: impl FnOnce() -> Value) -> Value {
    if let Some(v) = VALUES.with_borrow(|m| m.get(&i).cloned()) {
        return v;
    }
    let v = read(); // outside the borrow: a COM call can run the window procedure
    VALUES.with_borrow_mut(|m| m.insert(i, v.clone()));
    v
}

pub(super) fn value_text(i: usize, read: impl FnOnce() -> String) -> Rc<str> {
    match value(i, || Value::Text(read().into())) {
        Value::Text(s) => s,
        _ => "".into(),
    }
}

pub(super) fn value_switch(i: usize, read: impl FnOnce() -> Option<bool>) -> Option<bool> {
    match value(i, || Value::Switch(read())) {
        Value::Switch(v) => v,
        _ => None,
    }
}
