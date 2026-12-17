//! `nonNegativeInteger ::= [0-9]+`.

use winnow::stream::Stream;

use super::window::Window;
use crate::scanned::backtrack;
use crate::{Input, RdfResult};

/// Match a `nonNegativeInteger` and return its digits.
pub fn non_negative_integer<'a>(input: &mut Input<'a>) -> RdfResult<&'a str> {
    let window = Window::of(input);
    let digits = window
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    Window::open_run(input, digits)?;
    if digits == 0 {
        return Err(backtrack(input, "non_negative_integer"));
    }
    let text = input.next_slice(digits);
    Ok(core::str::from_utf8(text).expect("ASCII digits are UTF-8"))
}
