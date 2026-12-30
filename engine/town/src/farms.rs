//! Freeish's villages and guilds: what each of them grows, hunts or is known for.
//!
//! "Two villages groups exist: Blood Group lives in the outskirts. They rely on hunting more than farming. Soil Group lives
//! in the middle. They rely more on farming and fishing" (the World Lore, Kingdoms.md, which also says who belongs to
//! which). The plants have the sizes of its drawings (Flora.md). How a field is laid out is this engine's own.

use crate::geometry::V2;
use crate::ground::Kind;
use crate::raise::Raising;
use crate::sights::{Crop, Sight, beside};
use crate::signs::Words;
use crate::thing::{Roof, SourceId};

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Farm {
    /// "The 'Original' village, as some say, where Carbey was planted in mass." There are two, and "neither side will bend
    /// the knee".
    Carbeyland,
    /// "Named after a farmer who harvested an oversized Gyut that could fill a Darfaries stomach".
    BigGyut,
    /// "People from there were the first to plant Siguash in mass."
    SweetSiguash,
    /// "A village in the middle of other villages that would rarely be preyed upon by beasts."
    PeacefulLife,
    /// "A village named for being close to the water."
    Endland,
    /// "Big farming guild that controls several Gyut farms".
    GyutGuild,
    /// The same for Greenbread.
    GreenbreadGuild,
    /// "It was, and it still is, kinda far from everything." Its people hunt.
    Farplace,
    /// "The oldest village of the bunch". They hunt too.
    LishiesEater,
    /// "A guild of adventurers from the region", "named after Bagarisa for having two hearts".
    TwoHearts,
}

/// Which one it is, by the Atlas's own id for it without its town's name.
pub(crate) fn of(id: &str) -> Option<Farm> {
    Some(match id {
        "carbeyland" | "carbeyland-2" => Farm::Carbeyland,
        "big-gyut" => Farm::BigGyut,
        "sweet-siguash" => Farm::SweetSiguash,
        "peaceful-life" => Farm::PeacefulLife,
        "endland" => Farm::Endland,
        "gyut-farming-guild" => Farm::GyutGuild,
        "greenbread-farming-guild" => Farm::GreenbreadGuild,
        "farplace" => Farm::Farplace,
        "lishies-eater" => Farm::LishiesEater,
        "two-hearts-guild" => Farm::TwoHearts,
        _ => return None,
    })
}

/// How wide and how high a plant is, in metres.
fn size(crop: Crop) -> V2 {
    match crop {
        Crop::Gyut => [3.7, 2.5],
        Crop::Siguash => [3.7, 3.5],
        Crop::Greenbread => [13.0, 15.0],
    }
}

const CARBEY: Sight = Sight::Carbey;
const CRATE: [f32; 3] = [2.4, 1.5, 1.2];
const HIDES: [f32; 3] = [4.4, 0.4, 2.4];

impl Raising<'_> {
    /// Raises it. Answers with where one stands to see all of it, and with its house.
    pub(crate) fn freeish(&mut self, farm: Farm, at: V2, source: SourceId, roof: Roof) -> (V2, V2) {
        let (floors, ground, wide) = match farm {
            Farm::GyutGuild | Farm::GreenbreadGuild => (2, Kind::Field, 22.0),
            Farm::TwoHearts => (2, Kind::Paving, 24.0),
            Farm::Farplace | Farm::LishiesEater => (1, Kind::Lane, 15.0),
            _ => (1, Kind::Field, 15.0),
        };
        let (at, r) = self.meadow(at, [27.0, 24.0, 21.0, 17.0]);
        let part = r / 27.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * part, v * part);
        let field = [(-20.0, -17.0), (20.0, -17.0), (20.0, 8.0), (-20.0, 8.0)];
        let field = field.map(|(u, v)| spot(u, v));
        self.lay_area(source, &field, ground, &|k| !k.wet());
        // The way to the door goes through the middle.
        let way = [spot(0.0, -19.0), spot(0.0, 9.0)];
        let stone = if farm == Farm::TwoHearts {
            Kind::Paving
        } else {
            Kind::Lane
        };
        self.lay_line(source, &way, 1.8, stone, &|k| !k.wet());
        // The house first: whoever arrives looks at it.
        let house = [wide * part, 9.0 * part];
        self.works_house(spot(0.0, 14.0), turn, house, floors, roof, source);

        let name = match farm {
            Farm::GyutGuild => Some(Words::GyutGuild),
            Farm::GreenbreadGuild => Some(Words::GreenbreadGuild),
            Farm::TwoHearts => Some(Words::TwoHearts),
            _ => None,
        };
        if let Some(says) = name {
            // Between the windows of the two floors.
            let front = spot(0.0, 14.0 - 9.0 / 2.0);
            let front = beside(front, turn, 0.0, -0.1);
            let [wide, deep, _] = says.board();
            self.sight(
                Sight::Board { says },
                front,
                [wide, deep, 3.62],
                turn,
                source,
            );
        }

        let rows = |us: &[f32], vs: &[f32], crop: Crop| -> Vec<(Sight, V2, [f32; 3])> {
            let [w, high] = size(crop);
            us.iter()
                .flat_map(|u| vs.iter().map(move |v| [*u, *v]))
                .map(|m| (Sight::Plant { crop }, m, [w, w, high]))
                .collect()
        };
        let grain = |u: f32, wide: f32| (CARBEY, [u, -4.5], [wide * part, 23.0 * part, 1.2]);
        const BOTH: [f32; 6] = [-17.0, -12.0, -7.0, 7.0, 12.0, 17.0];
        const DOWN: [f32; 5] = [-14.6, -9.6, -4.6, 0.4, 5.4];
        let mut put = match farm {
            Farm::Carbeyland => vec![
                grain(-11.0, 16.0),
                grain(11.0, 16.0),
                (Sight::FarmSign, [0.0, -13.0], [6.6, 0.3, 5.0]),
            ],
            Farm::BigGyut => {
                let mut all = rows(&BOTH, &DOWN, Crop::Gyut);
                // It lies where one sees it from the street.
                all.retain(|(_, m, _)| !(m[0] > 0.0 && m[0] < 13.0 && m[1] < -4.0));
                all.push((Sight::GreatGyut, [7.8, -9.0], [5.2, 3.4, 3.6]));
                all
            }
            Farm::SweetSiguash => rows(&BOTH, &DOWN, Crop::Siguash),
            Farm::PeacefulLife => {
                let mut all = rows(&BOTH[..3], &DOWN, Crop::Gyut);
                all.push(grain(11.0, 16.0));
                all
            }
            Farm::Endland => {
                let mut all = rows(&BOTH[3..], &DOWN, Crop::Siguash);
                all.push((Sight::FishRack, [-10.0, -4.0], [8.0, 0.5, 2.6]));
                all.push((Sight::FishRack, [-10.0, -8.0], [8.0, 0.5, 2.6]));
                all.push((Sight::Rowboat, [-10.0, -13.0], [1.9, 5.0, 0.9]));
                all
            }
            Farm::GyutGuild => {
                let mut all = rows(&BOTH, &DOWN[..3], Crop::Gyut);
                for u in [-13.0, -9.4, 9.4, 13.0] {
                    let gyut = Sight::Crate { crop: Crop::Gyut };
                    all.push((gyut, [u, 3.8], CRATE));
                }
                all
            }
            Farm::GreenbreadGuild => {
                let mut all = rows(&[-13.0, 13.0], &[0.0], Crop::Greenbread);
                // The ones that are picked. "If it falls on you", so nobody stands below the others.
                for m in [[-6.6, -13.6], [6.2, -4.0], [5.2, 2.0]] {
                    all.push((Sight::Greenbread, m, [1.4, 1.4, 1.7]));
                }
                all
            }
            Farm::Farplace | Farm::LishiesEater => vec![
                (Sight::Hides, [-11.0, 1.6], HIDES),
                (Sight::Hides, [-11.0, -3.4], HIDES),
                (Sight::Hides, [11.0, 1.6], HIDES),
                (Sight::Campfire, [8.0, -8.0], [1.4, 1.4, 1.0]),
            ],
            Farm::TwoHearts => vec![
                (Sight::Hearts, [-6.4, -7.0], [2.6, 0.3, 5.4]),
                (Sight::Hearts, [6.4, -7.0], [2.6, 0.3, 5.4]),
                (Sight::Dummy, [12.0, -3.0], [1.0, 1.0, 1.9]),
                (Sight::Dummy, [15.0, -5.0], [1.0, 1.0, 1.9]),
                (Sight::Tent, [-13.0, -3.0], [4.0, 4.6, 2.6]),
            ],
        };
        if farm == Farm::LishiesEater {
            put.push((Sight::Tent, [-14.0, -11.0], [4.0, 4.6, 2.6]));
        }
        for (sight, m, large) in put {
            self.sight(sight, spot(m[0], m[1]), large, turn, source);
        }
        let people: &[(V2, V2)] = match farm {
            Farm::Farplace | Farm::LishiesEater => &[
                ([6.4, -9.4], [8.0, -8.0]),
                ([9.8, -9.0], [8.0, -8.0]),
                ([-8.6, -5.6], [-11.0, -3.4]),
            ],
            Farm::TwoHearts => &[
                ([10.6, -4.6], [12.0, -3.0]),
                ([13.6, -6.6], [15.0, -5.0]),
                ([-3.4, 5.0], [-1.0, 0.0]),
                ([-1.2, 3.6], [-3.4, 5.0]),
            ],
            Farm::GreenbreadGuild => &[([4.4, -5.0], [6.2, -4.0]), ([3.8, 0.4], [5.2, 2.0])],
            _ => &[([-4.6, -8.0], [-9.0, -8.0]), ([4.4, 0.6], [9.0, 0.6])],
        };
        let first = self.dice("freeish").roll();
        for (n, (at, to)) in people.iter().enumerate() {
            // No two of them look alike.
            let look = (first + n as f32 / people.len() as f32) % 1.0;
            self.stands_by(spot(at[0], at[1]), spot(to[0], to[1]), look);
        }
        (spot(1.5, -24.0), spot(0.0, 14.0))
    }
}
