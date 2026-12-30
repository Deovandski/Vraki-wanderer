//! Raises and checks every town, on every processor this computer has.

use crate::files::Files;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Instant;
use town::{Finding, Town};

/// What came of raising one town.
pub struct Raised {
    /// The town, or why there is none.
    pub town: Result<Town, String>,
    pub found: Vec<Finding>,
    pub took: u128,
}

impl Raised {
    /// Can one walk there?
    pub fn ready(&self) -> bool {
        self.why_not().is_none()
    }

    /// The first reason why one can't walk there yet.
    pub fn why_not(&self) -> Option<&str> {
        match &self.town {
            Err(why) => Some(why),
            Ok(_) => self
                .found
                .iter()
                .find(|f| f.stops())
                .map(|f| f.what.as_str()),
        }
    }
}

/// Raises every town and does `with` to each. Only what `with` returns is kept, because all towns at once are a lot.
pub fn every<T: Send>(
    files: &Files,
    with: impl Fn(&str, Raised) -> T + Sync,
) -> Result<BTreeMap<String, T>, String> {
    let ids = files.ids()?;
    let next = AtomicUsize::new(0);
    let done = Mutex::new(BTreeMap::new());
    thread::scope(|s| {
        for _ in 0..thread::available_parallelism().map_or(1, usize::from) {
            s.spawn(|| {
                while let Some(id) = ids.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let one = with(id, raise(files, id));
                    done.lock()
                        .expect("no thread stops here")
                        .insert(id.clone(), one);
                }
            });
        }
    });
    Ok(done.into_inner().expect("every thread is done"))
}

fn raise(files: &Files, id: &str) -> Raised {
    let started = Instant::now();
    let town = files.raise(id);
    Raised {
        took: started.elapsed().as_millis(),
        found: town.as_ref().map_or_else(|_| vec![], town::check),
        town,
    }
}

/// Prints how every town is.
pub fn tell(files: &Files) -> Result<(), String> {
    let told = every(files, |id, r| (r.ready(), words(id, &r)))?;
    for (_, words) in told.values() {
        print!("{words}");
    }
    let ready = told.values().filter(|t| t.0).count();
    println!("{ready} towns are ready, {} are not", told.len() - ready);
    Ok(())
}

fn words(id: &str, r: &Raised) -> String {
    let town = match &r.town {
        Ok(t) => t,
        Err(why) => return format!("not ready  {why}\n"),
    };
    let mut words = format!(
        "{} {id}: {} things on {} x {} cells of {:.2} m, begins at {:.0}, {:.0}, raised in {} ms\n",
        if r.ready() {
            "ready     "
        } else {
            "not ready "
        },
        town.things.len(),
        town.ground.w,
        town.ground.h,
        town.ground.cell,
        town.start.0[0],
        town.start.0[1],
        r.took,
    );
    for f in &r.found {
        words += &format!("             {}\n", f.what);
    }
    words
}
