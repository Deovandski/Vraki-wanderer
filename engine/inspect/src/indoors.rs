//! Nobody rides a Big Winga in a building: "make sure to not allow big winga inside of buildings" (Deovandski,
//! 2026-12-30).

use crate::files::Files;
use look::{Roofs, Scene};
use std::path::Path;

#[test]
fn a_big_winga_comes_to_no_room_and_under_no_roof() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let files = Files::open(&folder).unwrap();
    for id in ["sanbi", "tolerideme", "gandew", "forway"] {
        // Not through an open door either.
        let mut town = files.raise(id).unwrap();
        town.open_all();
        let scene = Scene::new(town);
        let town = &scene.town;
        // What `Wanderer::winga` of the web crate asks.
        let comes =
            |p: [f32; 2]| !town.indoors(p) && town.open_sky(p) && !Roofs::covered(&scene, p);
        let mut rooms = 0;
        for room in town.rooms.iter().filter(|r| r.up.is_none()) {
            let at = room.floor();
            assert!(!comes([at.x, at.z]), "{id}: {}", room.id);
            let doors = town
                .doors
                .iter()
                .filter(|d| town.rooms[d.room].id == room.id);
            for side in doors.map(|d| d.sides[1]) {
                assert!(!comes(side.stand.0), "{id}: behind the door of {}", room.id);
            }
            rooms += 1;
        }
        assert!(rooms > 3, "{id}: {rooms}");
        if id != "gandew" {
            assert!(comes(town.start.0), "{id}: and where a walk begins it does");
        }
    }
}
