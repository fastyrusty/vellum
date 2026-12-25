//! Safe inline arithmetic evaluator and pointer scrub helper for NumberField.

use ui8kit::Modifiers;

/// Evaluate a basic arithmetic expression (`+`, `-`, `*`, `/`, parentheses, unary `-`).
/// Returns `None` on empty, malformed, division-by-zero, or non-finite inputs.
pub fn eval_math(input: &str) -> Option<f64> {
    let mut parser = Parser::new(input);
    let value = parser.parse_expr()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() || !value.is_finite() {
        return None;
    }
    Some(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut lhs = self.parse_term()?;
        while let Some(op) = self.peek() {
            if op == b'+' || op == b'-' {
                self.pos += 1;
                let rhs = self.parse_term()?;
                lhs = if op == b'+' { lhs + rhs } else { lhs - rhs };
            } else {
                break;
            }
        }
        Some(lhs)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut lhs = self.parse_unary()?;
        while let Some(op) = self.peek() {
            if op == b'*' || op == b'/' {
                self.pos += 1;
                let rhs = self.parse_unary()?;
                if op == b'/' {
                    if rhs.abs() < f64::EPSILON {
                        return None;
                    }
                    lhs /= rhs;
                } else {
                    lhs *= rhs;
                }
            } else {
                break;
            }
        }
        Some(lhs)
    }

    fn parse_unary(&mut self) -> Option<f64> {
        match self.peek()? {
            b'-' => {
                self.pos += 1;
                Some(-self.parse_unary()?)
            }
            b'+' => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<f64> {
        if self.peek()? == b'(' {
            self.pos += 1;
            let val = self.parse_expr()?;
            if self.peek()? != b')' {
                return None;
            }
            self.pos += 1;
            return Some(val);
        }
        self.skip_ws();
        let start = self.pos;
        let mut saw_dot = false;
        let mut saw_digit = false;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_digit() {
                saw_digit = true;
                self.pos += 1;
            } else if b == b'.' && !saw_dot {
                saw_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if !saw_digit {
            return None;
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        slice.parse::<f64>().ok()
    }
}

/// Step size for NumberField scrub and wheel interactions:
/// default = 1.0, Shift = 8.0 (1 UI8Kit grid unit), Alt = 0.1.
pub const fn step_for_modifiers(modifiers: Modifiers) -> f64 {
    if modifiers.alt {
        0.1
    } else if modifiers.shift {
        8.0
    } else {
        1.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrubState {
    pub origin_x: f32,
    pub start_value: f64,
}

impl ScrubState {
    pub fn begin(origin_x: f32, start_value: f64) -> Self {
        Self {
            origin_x,
            start_value,
        }
    }

    /// Compute the scrubbed value from current pointer X and active modifiers.
    pub fn value_at(self, current_x: f32, modifiers: Modifiers) -> f64 {
        let delta_px = (current_x - self.origin_x) as f64;
        let step = step_for_modifiers(modifiers);
        // 2 px of drag = 1 step
        let steps = (delta_px / 2.0).round();
        self.start_value + steps * step
    }
}
