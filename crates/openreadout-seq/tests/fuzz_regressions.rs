//! Fuzz regressions for the CRAM entropy codecs: inputs from the `seq_cram_codecs` target in
//! `fuzz/` that made a decoder run for tens of seconds, kept in
//! `tests/fixtures/malformed/seq_cram_codecs-*.bin`. As in the fuzz target, the first byte picks
//! the codec. Each input must decode or fail quickly, without a panic.

use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Generous for a debug build: the fixed decoders take milliseconds on these inputs.
const SLOW: Duration = Duration::from_secs(5);

#[test]
fn cram_codec_fixtures_finish_quickly() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/malformed");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("seq_cram_codecs-"))
        })
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no seq_cram_codecs fixtures found");
    let mut slow = Vec::new();
    for p in paths {
        let data = std::fs::read(&p).unwrap();
        let Some((&m, body)) = data.split_first() else {
            continue;
        };
        let start = Instant::now();
        let r = openreadout_seq::cram::decode_codec(4 + m % 5, body);
        let took = start.elapsed();
        eprintln!("{}: {took:?} {:?}", p.display(), r.as_ref().map(Vec::len));
        if took >= SLOW {
            slow.push(format!("{} took {took:?}", p.display()));
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}
