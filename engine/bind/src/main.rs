//! `bind <web.wasm> <folder>`: writes `engine-<hash>.js` and `engine-<hash>.wasm` for the website, and `engine.json`,
//! which names them.
//!
//! wasm-bindgen's own tool has to be the same version as its library. As a crate of this workspace it always is.

use std::error::Error;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use wasm_bindgen_cli_support::Bindgen;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(wasm), Some(folder)) = (args.next(), args.next()) else {
        return Err("usage: bind <web.wasm> <folder>".into());
    };
    let folder = Path::new(&folder);
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder)?;
    // The name changes with what is inside, so a browser never pairs an old half with a new one.
    let mut hash = DefaultHasher::new();
    fs::read(&wasm)?.hash(&mut hash);
    let name = format!("engine-{:08x}", hash.finish() as u32);
    Bindgen::new()
        .input_path(&wasm)
        .out_name(&name)
        .web(true)?
        .typescript(false)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate(folder)?;
    fs::write(
        folder.join("engine.json"),
        format!("{{\"name\": \"{name}\"}}\n"),
    )?;
    println!("{}", folder.join(name).display());
    Ok(())
}
