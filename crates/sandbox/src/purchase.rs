//! Display-side purchase limits. The server alone grants items and charges CPs.
pub fn maximum(balance: u64, price: u32, occupied: usize) -> u32 {
    if price == 0 {
        return 0;
    }
    (balance / u64::from(price)).min(40_usize.saturating_sub(occupied) as u64) as u32
}
pub struct Purchase {
    pub npc: u32,
    pub item: u32,
    pub text: String,
    pub confirm: bool,
    pub select_all: bool,
}
impl Purchase {
    pub fn new(npc: u32, item: u32) -> Self {
        Self {
            npc,
            item,
            text: "1".into(),
            confirm: false,
            select_all: true,
        }
    }
    pub fn amount(&self) -> Option<u32> {
        self.text.parse().ok().filter(|n| *n > 0)
    }
    pub fn edit(&mut self, text: &str, backspace: bool) {
        if self.confirm {
            return;
        }
        if backspace {
            if self.select_all {
                self.text.clear();
            } else {
                self.text.pop();
            }
            self.select_all = false;
        } else if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
            let length = if self.select_all { 0 } else { self.text.len() };
            if length + text.len() <= 9 {
                if self.select_all {
                    self.text.clear();
                    self.select_all = false;
                }
                self.text.push_str(text);
            }
        }
    }
}
#[cfg(test)]
#[path = "tests/purchase.rs"]
mod tests;
