//! Conformance vectors of a module of this repository: fixed requests and
//! the SHA-256 of the answer each must produce.
//!
//! Implements the determinism check of `space-model.md` section 4 item 6
//! for the modules here. A vector directory holds, per vector,
//! `NAME.request.bin` (the request bytes of `client-compute.md` section
//! 4), `NAME.tiles.bin` (always the empty tile list: the layers read no
//! tiles), and `NAME.sha256` (lowercase hex of the expected answer), plus
//! `index.json` saying what each covers. The core library's determinism
//! harness runs the built module over them natively and under Node and
//! requires these hashes from both.
//!
//! Requests carry origin 0 and span 0, as the hub sends them to a layer
//! with `usesOrigin` false and `spanSeconds` 0.

use std::fmt::Write as _;
use std::path::Path;

use gx_core::module_io::{encode_request, encode_tiles, ModuleRequest};
use gx_core::sha256::{sha256, to_hex};
use gx_module_guest::{run_compile, Module};

/// The frame of the vectors' keys: the frame the layers are published for
/// by default (`scripts/publish.sh`).
pub const FRAME: u64 = 4;

/// One conformance vector.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Vector {
    /// File name stem.
    pub name: &'static str,
    /// The chunk key.
    pub key: &'static str,
    /// What the vector covers.
    pub why: &'static str,
}

/// The vectors: the six level 0 keys of [`FRAME`] and one key of level 1.
pub const VECTORS: [Vector; 7] = [
    v("01-face-0", "s-4-0-0-0-0", "level 0, face 0: the gas tile"),
    v("02-face-1", "s-4-1-0-0-0", "level 0, face 1: the gas tile"),
    v("03-face-2", "s-4-2-0-0-0", "level 0, face 2: the gas tile"),
    v("04-face-3", "s-4-3-0-0-0", "level 0, face 3: the gas tile"),
    v("05-face-4", "s-4-4-0-0-0", "level 0, face 4: the gas tile"),
    v("06-face-5", "s-4-5-0-0-0", "level 0, face 5: the gas tile"),
    v(
        "07-level-1",
        "s-4-3-1-1-0",
        "level 1: the empty gas tile flagged ENDS",
    ),
];

const fn v(name: &'static str, key: &'static str, why: &'static str) -> Vector {
    Vector { name, key, why }
}

impl Vector {
    /// The request bytes.
    pub fn request(&self) -> Vec<u8> {
        encode_request(&ModuleRequest {
            origin_utc_ms: 0,
            span_seconds: 0,
            span_index: 0,
            key: self.key.parse().expect("conformance keys parse"),
        })
    }

    /// The tile bytes: the empty list.
    pub fn tiles(&self) -> Vec<u8> {
        encode_tiles(&[]).expect("the empty list encodes")
    }

    /// The answer module `M` returns, computed natively through its own
    /// `gx_compile` path.
    pub fn answer<M: Module>(&self) -> Result<Vec<u8>, String> {
        run_compile::<M>(&self.request(), &self.tiles())
    }
}

/// Every file of the vector directory of module `M`, `(file name,
/// bytes)`, in name order.
pub fn files<M: Module>() -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    let mut index = String::from("{\n  \"cases\": {\n");
    for (i, vec) in VECTORS.iter().enumerate() {
        let hash = to_hex(&sha256(&vec.answer::<M>()?));
        out.push((format!("{}.request.bin", vec.name), vec.request()));
        out.push((
            format!("{}.sha256", vec.name),
            format!("{hash}\n").into_bytes(),
        ));
        out.push((format!("{}.tiles.bin", vec.name), vec.tiles()));
        let comma = if i + 1 < VECTORS.len() { "," } else { "" };
        let _ = write!(
            index,
            "    \"{}\": {{\n      \"key\": \"{}\",\n      \"origin_utc_ms\": 0,\n      \"span_index\": 0,\n      \"span_seconds\": 0,\n      \"sha256\": \"{}\",\n      \"sources\": [],\n      \"why\": \"{}\"\n    }}{comma}\n",
            vec.name, vec.key, hash, vec.why
        );
    }
    index.push_str("  }\n}\n");
    out.push(("index.json".to_string(), index.into_bytes()));
    out.sort();
    Ok(out)
}

/// Writes every file of [`files`] for module `M` into `dir`, creating it
/// if needed.
pub fn write<M: Module>(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for (name, bytes) in files::<M>()? {
        let p = dir.join(name);
        std::fs::write(&p, bytes).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

/// Whether the files in `dir` are exactly [`files`] of module `M`: the
/// names, in order, and every byte. Returns the first difference.
pub fn check<M: Module>(dir: &Path) -> Result<(), String> {
    let want = files::<M>()?;
    let mut have: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    have.sort();
    let names: Vec<&String> = want.iter().map(|(n, _)| n).collect();
    if have.iter().collect::<Vec<_>>() != names {
        return Err(format!("{}: files {have:?}, want {names:?}", dir.display()));
    }
    for (name, bytes) in want {
        let p = dir.join(&name);
        let got = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if got != bytes {
            return Err(format!("{} differs", p.display()));
        }
    }
    Ok(())
}
