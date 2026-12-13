//! Display-only grouping; wire/database amounts remain numeric.
pub fn text(value: impl ToString) -> String {
    let value = value.to_string();
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return value;
    }
    let mut out = String::with_capacity(value.len() + value.len() / 3);
    for (i, c) in value.chars().enumerate() {
        if i > 0 && (value.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
#[cfg(test)]
#[path = "tests/currency.rs"]
mod tests;
