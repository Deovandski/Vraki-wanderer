//! What somebody can pay with. "Having that system makes sense for my end goal plan" (Deovandski, 2026-12-31).
//!
//! All prices are in pearls, as the Atlas counts them (`world/travel.json`): the other three balls are only worth more of
//! them.

/// The balls that somebody carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purse {
    /// It never gets empty. Whoever walks now is Deovandski himself, who "has infinity balls to do whatever".
    Endless,
    /// So many pearls.
    Holds(u32),
}

impl Purse {
    /// Pays so many pearls. Says whether there were enough, and takes nothing when there weren't.
    pub fn pay(&mut self, pearls: u32) -> bool {
        match self {
            Purse::Endless => true,
            Purse::Holds(have) => match have.checked_sub(pearls) {
                Some(left) => {
                    *have = left;
                    true
                }
                None => false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Purse;

    #[test]
    fn nobody_pays_more_than_they_have() {
        let mut purse = Purse::Holds(7);
        assert!(purse.pay(5) && purse == Purse::Holds(2));
        assert!(!purse.pay(3) && purse == Purse::Holds(2), "nothing is gone");
        let mut endless = Purse::Endless;
        assert!(endless.pay(u32::MAX) && endless == Purse::Endless);
    }
}
