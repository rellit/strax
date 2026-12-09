//! The functions of API 1 (docs/EXTENSIONS.md): Strax calls the two
//! exports, the module calls `strax.read` for the bytes it shows.

use std::sync::{Mutex, PoisonError};

use crate::{BYTES_PER_LINE, line_count, offset_digits, push_line};

#[link(wasm_import_module = "strax")]
unsafe extern "C" {
    /// Copies up to `length` bytes of the file from `offset` to `pointer`
    /// and returns how many; 0 from the end of the file on.
    #[link_name = "read"]
    fn strax_read(offset: i64, pointer: *mut u8, length: i32) -> i32;
}

/// The last answer; Strax copies it before the next call.
static ANSWER: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// The number of lines of the view for a file of `size` bytes.
#[unsafe(no_mangle)]
pub extern "C" fn strax_view_lines(_view: i32, size: i64) -> i64 {
    line_count(size as u64) as i64
}

/// The lines from `first` on, at most `count`: the answer's address in the
/// high half of the result, its length in the low half.
#[unsafe(no_mangle)]
pub extern "C" fn strax_view_render(_view: i32, size: i64, first: i64, count: i32) -> i64 {
    let size = size as u64;
    let lines = line_count(size);
    let first = (first as u64).min(lines);
    let end = first.saturating_add(count.max(0) as u64).min(lines);
    let start = first * BYTES_PER_LINE;
    let wanted = ((end - first) * BYTES_PER_LINE).min(size.saturating_sub(start));
    let mut bytes = vec![0; wanted as usize];
    let read = read(start, &mut bytes);
    bytes.truncate(read);

    let mut answer = ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
    answer.clear();
    let digits = offset_digits(size);
    // The last line may hold fewer bytes or none: it is where the next
    // byte would go.
    let per_line = BYTES_PER_LINE as usize;
    for (index, line) in (first..end).enumerate() {
        let from = (index * per_line).min(bytes.len());
        let to = (from + per_line).min(bytes.len());
        push_line(&mut answer, line * BYTES_PER_LINE, &bytes[from..to], digits);
    }
    // Addresses and lengths fit 32 bits in a 32-bit module.
    let pointer = answer.as_ptr() as u32;
    let length = answer.len() as u32;
    (i64::from(pointer) << 32) | i64::from(length)
}

/// Fills `buffer` with the file's bytes from `offset` on, until it is full
/// or the file ends; returns how many were read.
fn read(offset: u64, buffer: &mut [u8]) -> usize {
    let mut filled = 0;
    while filled < buffer.len() {
        let rest = &mut buffer[filled..];
        let length = i32::try_from(rest.len()).unwrap_or(i32::MAX);
        // SAFETY: `strax.read` writes at most `length` bytes at the pointer,
        // and `rest` holds at least that many; nothing else uses `rest`
        // during the call.
        let count =
            unsafe { strax_read((offset + filled as u64) as i64, rest.as_mut_ptr(), length) };
        if count <= 0 {
            break;
        }
        filled += count as usize;
    }
    filled
}
