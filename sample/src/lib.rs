/// Limit a counter to ten.
pub fn cap(n: u8) -> u8 {
    if n > 10 { 10 } else { n }
}
