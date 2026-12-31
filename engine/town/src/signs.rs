//! What is written on signs, in the Vraki script.
//!
//! Every word here is in English, as in the Atlas. The walk page has the same words under the same key, so that the site
//! can say them in the language it is read in: a test holds the two together.

use crate::Town;
use crate::shops::{CLOTH, FOOT};
use crate::sights::Sight;
use crate::thing::{Stand, Thing};

/// What a sign says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Words {
    /// The name that two villages have.
    Carbeyland,
    /// Over the door of a guild in Freeish.
    GyutGuild,
    /// Over that of another one.
    GreenbreadGuild,
    /// And of the adventurers there.
    TwoHearts,
    // The taverns and whatever else has a sign in `taverns.rs`.
    /// In Forway.
    BrokenKnuckle,
    /// There too.
    BlackBathtub,
    /// And outside of its gates.
    WoodPeoplePicker,
    /// In Old Fuhrair.
    FallingRock,
    /// In Sanbi.
    DeadWozen,
    /// There too.
    Miirin,
    /// North of the castle there.
    ShavedBagarisa,
    /// A block from the fountain there.
    BiggestCatch,
    /// In Tolerideme.
    CorkscrewAndShovel,
    /// In Waterfall.
    DrunkStep,
    /// In Wingarest.
    OldBert,
    /// There too.
    SleepyJona,
    /// In Gandew.
    Payupfront,
    /// In Sanbi and in Tastyleaf.
    HalfCruros,
    // Schools, factories and other trades.
    /// The first of Forway's nine schools.
    CookingSchool,
    /// The second.
    TailoringSchool,
    /// The third.
    ConstructionSchool,
    /// The fourth.
    AccountingSchool,
    /// The fifth.
    HistorianSchool,
    /// The sixth.
    BlacksmithingSchool,
    /// The seventh.
    CombatSchool,
    /// The eighth.
    AdventurerSchool,
    /// The ninth.
    SoulEnergySchool,
    /// In Waterfall.
    CakeFactory,
    /// In Tolerideme.
    HeavyClub,
    /// Over the gate of a bathhouse in Flatland.
    OutBalls,
    /// Over that of the other one.
    InBalls,
    /// In Tolerideme.
    AlcoholSchool,
    /// There too.
    Redtree,
    /// In Sweetlake.
    BlackGold,
    /// In Ganyrami.
    Fishery,
    /// In Blood City.
    NariOffice,
    /// There too.
    ColdStore,
    /// In Sanbi.
    Dockyard,
    /// There too.
    FishDrier,
    /// And there.
    FishOil,
    /// And there, as the Atlas writes it.
    BombFactory,
    /// On the side of the kingdom's public wagon.
    SharedWagon,
    /// An inn, a hostel or a hotel, by its number in the list of `inns.rs`.
    Inn {
        /// Which one.
        n: u8,
    },
}

impl Words {
    /// All of them but the inns.
    const NAMED: [Words; 42] = [
        Words::Carbeyland,
        Words::GyutGuild,
        Words::GreenbreadGuild,
        Words::TwoHearts,
        Words::BrokenKnuckle,
        Words::BlackBathtub,
        Words::WoodPeoplePicker,
        Words::FallingRock,
        Words::DeadWozen,
        Words::Miirin,
        Words::ShavedBagarisa,
        Words::BiggestCatch,
        Words::CorkscrewAndShovel,
        Words::DrunkStep,
        Words::OldBert,
        Words::SleepyJona,
        Words::Payupfront,
        Words::HalfCruros,
        Words::CookingSchool,
        Words::TailoringSchool,
        Words::ConstructionSchool,
        Words::AccountingSchool,
        Words::HistorianSchool,
        Words::BlacksmithingSchool,
        Words::CombatSchool,
        Words::AdventurerSchool,
        Words::SoulEnergySchool,
        Words::CakeFactory,
        Words::HeavyClub,
        Words::OutBalls,
        Words::InBalls,
        Words::AlcoholSchool,
        Words::Redtree,
        Words::BlackGold,
        Words::Fishery,
        Words::NariOffice,
        Words::ColdStore,
        Words::Dockyard,
        Words::FishDrier,
        Words::FishOil,
        Words::BombFactory,
        Words::SharedWagon,
    ];

    /// All of them.
    pub fn all() -> impl Iterator<Item = Words> {
        let inns = (0..crate::inns::NAMES.len()).filter_map(|n| u8::try_from(n).ok());
        Words::NAMED
            .into_iter()
            .chain(inns.map(|n| Words::Inn { n }))
    }

    /// What is written there.
    pub fn text(self) -> &'static str {
        match self {
            Words::Carbeyland => "Carbeyland",
            Words::GyutGuild => "Gyut Farming Guild",
            Words::GreenbreadGuild => "Greenbread Farming Guild",
            Words::TwoHearts => "Two Hearts",
            Words::BrokenKnuckle => "Broken Knuckle",
            Words::BlackBathtub => "The Black Bathtub",
            Words::WoodPeoplePicker => "The Wood People Picker",
            Words::FallingRock => "Falling Rock Tavern",
            Words::DeadWozen => "The Dead Wozen",
            Words::Miirin => "Miirin's Cookery",
            Words::ShavedBagarisa => "Shaved Bagarisa",
            Words::BiggestCatch => "The Biggest Catch",
            Words::CorkscrewAndShovel => "The Corkscrew & Shovel",
            Words::DrunkStep => "Drunk Step Bar",
            Words::OldBert => "Old Bert's Bar",
            Words::SleepyJona => "Sleepy Jona",
            Words::Payupfront => "Randy's Payupfront",
            Words::HalfCruros => "Half-Cruros",
            Words::CookingSchool => "Cooking School",
            Words::TailoringSchool => "Tailoring School",
            Words::ConstructionSchool => "Construction School",
            Words::AccountingSchool => "Accounting School",
            Words::HistorianSchool => "Historian/Teaching School",
            Words::BlacksmithingSchool => "Blacksmithing School",
            Words::CombatSchool => "Combat School",
            Words::AdventurerSchool => "Adventurer School",
            Words::SoulEnergySchool => "Soul Energy School",
            Words::CakeFactory => "Finger Cake Factory",
            Words::HeavyClub => "The 300kg Club",
            Words::OutBalls => "OutBalls",
            Words::InBalls => "InBalls",
            Words::AlcoholSchool => "The Alcohol School",
            Words::Redtree => "Redtree Processing Center",
            Words::BlackGold => "Black Gold Trading",
            Words::Fishery => "Buna's Fishery",
            Words::NariOffice => "Nari Extraction Coordination Office",
            Words::ColdStore => "Animal Part Extraction Facility",
            Words::Dockyard => "Sanbi Dockyard",
            Words::FishDrier => "Sanbi Fish Drier Factory",
            Words::FishOil => "Sanbi Fish Oil Extractor",
            Words::BombFactory => "Ungady's factory",
            Words::SharedWagon => "Shared Wagon",
            Words::Inn { n } => crate::inns::NAMES.get(usize::from(n)).unwrap_or(&""),
        }
    }

    /// The walk page's name for it: the text in small letters, with a hyphen for everything that is no letter.
    pub fn key(self) -> String {
        let words = self.text().to_lowercase();
        let words = words.replace('\'', "");
        let words: Vec<&str> = words
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        words.join("-")
    }

    /// How large the board over a door is for it: across, from front to back, and up.
    pub(crate) fn board(self) -> [f32; 3] {
        // The script is as wide as this for each letter, with some room at both ends.
        const LETTER: f32 = 0.72;
        let letters = self.text().chars().count() as f32;
        [letters * LETTER + 0.5, 0.12, 1.05]
    }
}

/// How low and how high the board of a sign hangs, in metres.
pub type Hangs = [f32; 2];

/// What a thing says, and where on it that is written: `None` for whatever is no sign.
pub fn says(t: &Thing) -> Option<(Words, Hangs)> {
    match t.stand {
        // On its side, and it is as long as its team.
        Stand::Sight(Sight::SharedWagon) => Some((Words::SharedWagon, [1.2, 2.4])),
        Stand::Sight(Sight::FarmSign) => Some((Words::Carbeyland, [t.high * 0.6, t.high * 0.98])),
        Stand::Sight(Sight::Board { says }) => {
            // Where there is less room for it, all of it is smaller.
            let [wide, _, high] = says.board();
            Some((says, [t.high - high * t.w / wide, t.high]))
        }
        // The picture on a board of its own, which is as high as it is wide.
        Stand::Sight(Sight::TavernSign { n }) => {
            let words = crate::taverns::NAMES.get(usize::from(n))?;
            Some((*words, [t.high - 0.2 - t.w, t.high - 0.2]))
        }
        _ => None,
    }
}

impl Town {
    /// The walk page's key for what a thing in this town says, and where on it that is written. A shop has a picture
    /// instead of words, and the page says what kind of shop it is, as on the map.
    pub fn says(&self, t: &Thing) -> Option<(String, Hangs)> {
        if let Stand::Shop(n) = t.stand {
            let (id, _) = self.fronts.get(usize::from(n))?;
            return Some((format!("kind-{id}"), [FOOT, t.high]));
        }
        if let Stand::Stall(n) = t.stand {
            let (id, _) = self.fronts.get(usize::from(n))?;
            return Some((format!("kind-{id}"), [CLOTH[0], t.high]));
        }
        says(t).map(|(words, hangs)| (format!("sign-{}", words.key()), hangs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's words are the ones on the sign, so that every translation is of what is written there.
    #[test]
    fn the_walk_page_has_every_word_that_is_on_a_sign() {
        let page = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/pages/walk.astro");
        let page = std::fs::read_to_string(page).unwrap();
        for words in Words::all() {
            let span = format!(
                r#"<span data-k="sign-{}">{}</span>"#,
                words.key(),
                words.text().replace('&', "&amp;")
            );
            assert!(page.contains(&span), "the page has no {span}");
        }
        assert_eq!(Words::GreenbreadGuild.key(), "greenbread-farming-guild");
    }
}
