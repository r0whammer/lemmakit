/// Enforce a minimum quota.
pub fn floor(n: u8) -> u8 {
    if n < 3 { 3 } else { n }
}
