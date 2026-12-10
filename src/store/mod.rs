//! Global stores (zustand-like). Each `#[writable]` fn declares a named
//! global signal: on the client it becomes a vanilla-JS signal keyed by the
//! fn name; on the server it lives for the duration of the render.

use zipper::writable;

#[writable]
pub fn count() -> i64 {
    0
}

#[writable]
pub fn note() -> String {
    String::from("hello zipper")
}
