//! The ozone module through its module entry points: the conformance
//! vectors on disk are its answers, and every answer is one a sheet layer
//! may give (`matter-format.md` 14.7, `client-compute.md` 2.2).

use std::path::PathBuf;

use gas_layer::conformance::{self, VECTORS};
use gx_core::gas::{self, Gas};
use gx_core::key::{ChunkKey, SurfaceKey};
use gx_core::module_io::{encode_request, encode_tiles, ModuleRequest};
use gx_core::validate::LayerKind;
use gx_core::validate_for_kind;
use gx_module_guest::{run_compile, run_sources};
use ozone_module::{gas_tile, OzoneModule};

fn compile(key: &str) -> Vec<u8> {
    let req = ModuleRequest {
        origin_utc_ms: 0,
        span_seconds: 0,
        span_index: 0,
        key: key.parse().unwrap(),
    };
    run_compile::<OzoneModule>(&encode_request(&req), &encode_tiles(&[]).unwrap()).unwrap()
}

#[test]
fn vectors_on_disk_are_the_answers() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/ozone");
    assert_eq!(conformance::check::<OzoneModule>(&dir), Ok(()));
}

#[test]
fn every_answer_validates_under_a_sheet_layer() {
    let mut keys: Vec<String> = VECTORS.iter().map(|v| v.key.to_string()).collect();
    keys.extend(
        [
            "registry",
            "frame-4",
            "4-1-0-1-0",
            "s-3-2-6-30-33",
            "s-4-0-2-3-1",
        ]
        .iter()
        .map(|k| k.to_string()),
    );
    for key in keys {
        let b = compile(&key);
        assert_eq!(
            validate_for_kind(&key, &b, LayerKind::Sheet),
            Ok(()),
            "{key}"
        );
    }
}

#[test]
fn level_0_holds_the_gas_and_level_1_ends() {
    for face in 0..6u8 {
        let k = SurfaceKey::new(4, face, 0, 0, 0).unwrap();
        let b = compile(&ChunkKey::Surface(k).to_string());
        assert_eq!(gas::decode(&k, &b), Ok(Gas::Tile(Box::new(gas_tile(&k)))));
        for (level, x, y) in [(1u8, 0u32, 0u32), (1, 1, 1), (3, 7, 2)] {
            let k = SurfaceKey::new(4, face, level, x, y).unwrap();
            let b = compile(&ChunkKey::Surface(k).to_string());
            assert_eq!(gas::decode(&k, &b), Ok(Gas::Empty { key: k, ends: true }));
        }
    }
}

#[test]
fn reads_nothing_and_answers_alike_every_time() {
    let req = encode_request(&ModuleRequest {
        origin_utc_ms: 0,
        span_seconds: 0,
        span_index: 0,
        key: "s-4-2-0-0-0".parse().unwrap(),
    });
    let ids = run_sources::<OzoneModule>(&req).unwrap();
    assert_eq!(
        gx_core::module_io::decode_source_ids(&ids).unwrap(),
        Vec::<u64>::new()
    );
    assert_eq!(compile("s-4-2-0-0-0"), compile("s-4-2-0-0-0"));
}
