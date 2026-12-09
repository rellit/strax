//! How long the hex editor's search takes through a large file (M20).

use strax_core::extension::Source;
use strax_core::{ByteDirection, find_bytes};

/// Searches 100 MB for bytes that are not there, so every byte is read
/// and compared once, from the file in the page cache, through the same
/// `Source` the hex editor reads with. Run with
/// `cargo test --release -p strax-core --test byte_search -- --ignored --nocapture`
#[test]
#[ignore = "measurement; run in release mode"]
fn searching_100_mb_for_missing_bytes_is_fast() {
    const SIZE: usize = 100 * 1024 * 1024;
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("large.bin");
    // Pseudo-random bytes below 0xf0, so the needle cannot occur.
    let mut state: u32 = 0x1234_5678;
    let bytes: Vec<u8> = (0..SIZE)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((state >> 24) % 0xf0) as u8
        })
        .collect();
    std::fs::write(&path, &bytes).expect("write");
    drop(bytes);
    let needle = [0xf1, 0xf2, 0xf3, 0xf4];
    for direction in [ByteDirection::Forward, ByteDirection::Backward] {
        let mut timings = Vec::new();
        for _ in 0..7 {
            let mut source = Source::open(&path).expect("open");
            let len = source.len();
            let start = match direction {
                ByteDirection::Forward => 0,
                ByteDirection::Backward => len,
            };
            let begun = std::time::Instant::now();
            let found = find_bytes(
                &needle,
                len,
                start,
                direction,
                |offset, buffer: &mut [u8]| source.read_at(offset, buffer),
                || false,
            );
            timings.push(begun.elapsed());
            assert_eq!(found.expect("read"), None);
        }
        timings.sort();
        eprintln!(
            "{direction:?} through 100 MiB without a match: median {:?}, min {:?}, max {:?}",
            timings[timings.len() / 2],
            timings[0],
            timings[timings.len() - 1]
        );
    }
}
