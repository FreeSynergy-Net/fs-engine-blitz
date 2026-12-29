//! Tests: the engine passes every row of the conformance suite of the contract kit, the same rows as every other engine.
//!
//! Pattern: Conformance suite (the kit runs the rows against any `EngineDraw`).

mod common;

use common::engine;
use fs_core_engine_kit::run_engine;

#[test]
fn the_blitz_engine_passes_every_row() {
    let report = run_engine(&engine());
    assert!(report.is_complete(), "{:?}", report.rows);
}
