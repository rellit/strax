//! Reading the imports of a WebAssembly module, to check a built grammar
//! asks only for what tree-sitter's Wasm runtime provides, and a built
//! extension only for what Strax gives extensions.

/// Imports tree-sitter's runtime provides to a grammar: the dynamic-linking
/// values and builtins of `ts_wasm_store__provide_builtin_import`
/// (tree-sitter 0.27.2, `src/wasm_store.c`) and the C library subset of
/// `src/wasm-stdlib/imports.txt`. Check both when updating tree-sitter.
pub const ALLOWED_IMPORTS: &[&str] = &[
    "__memory_base",
    "__table_base",
    "__stack_pointer",
    "__indirect_function_table",
    "memory",
    "__assert_fail",
    "__cxa_atexit",
    "args_get",
    "args_sizes_get",
    "abort",
    "proc_exit",
    "emscripten_notify_memory_growth",
    "tree_sitter_debug_message",
    "calloc",
    "free",
    "iswalnum",
    "iswalpha",
    "iswblank",
    "iswdigit",
    "iswlower",
    "iswpunct",
    "iswspace",
    "iswupper",
    "iswxdigit",
    "malloc",
    "memchr",
    "memcmp",
    "memcpy",
    "memmove",
    "memset",
    "realloc",
    "strcmp",
    "strlen",
    "strncat",
    "strncmp",
    "strncpy",
    "towlower",
    "towupper",
];

const MAGIC: &[u8] = b"\0asm\x01\0\0\0";
const IMPORT_SECTION: u8 = 2;

/// The imports of the module `bytes`: module and name of each.
pub fn imports(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let mut reader = Reader {
        bytes,
        at: MAGIC.len(),
    };
    if !bytes.starts_with(MAGIC) {
        return Err("not a WebAssembly module".into());
    }
    let mut names = Vec::new();
    while reader.at < bytes.len() {
        let id = reader.byte()?;
        let size = reader.leb()?;
        let end = reader.at + size;
        if id == IMPORT_SECTION {
            for _ in 0..reader.leb()? {
                let module = reader.name()?;
                names.push((module, reader.name()?));
                reader.import_description()?;
            }
        }
        reader.at = end;
    }
    Ok(names)
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let byte = *self
            .bytes
            .get(self.at)
            .ok_or("module ends in the middle of a section")?;
        self.at += 1;
        Ok(byte)
    }

    /// An unsigned LEB128 number.
    fn leb(&mut self) -> Result<usize, String> {
        let mut value = 0usize;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            value |= usize::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err("number too long".into())
    }

    fn name(&mut self) -> Result<String, String> {
        let len = self.leb()?;
        let bytes = self
            .bytes
            .get(self.at..self.at + len)
            .ok_or("name past the end of the module")?;
        self.at += len;
        String::from_utf8(bytes.to_vec()).map_err(|_| "name is not UTF-8".to_string())
    }

    /// Skips what an import is: function type, table, memory or global.
    fn import_description(&mut self) -> Result<(), String> {
        match self.byte()? {
            0 => self.leb().map(drop),
            1 => {
                self.byte()?;
                self.limits()
            }
            2 => self.limits(),
            3 => self.byte().and_then(|_| self.byte()).map(drop),
            kind => Err(format!("unknown import kind {kind}")),
        }
    }

    fn limits(&mut self) -> Result<(), String> {
        let flags = self.byte()?;
        self.leb()?;
        if flags & 1 != 0 {
            self.leb()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_of_a_function_and_a_memory_are_listed() {
        let mut module = MAGIC.to_vec();
        let section = [
            2, // two imports
            3, b'e', b'n', b'v', 6, b'm', b'a', b'l', b'l', b'o', b'c', 0, 0, // func type 0
            3, b'e', b'n', b'v', 6, b'm', b'e', b'm', b'o', b'r', b'y', 2, 0,
            1, // memory min 1
        ];
        module.push(IMPORT_SECTION);
        module.push(section.len() as u8);
        module.extend_from_slice(&section);
        assert_eq!(
            imports(&module),
            Ok(vec![
                ("env".to_string(), "malloc".to_string()),
                ("env".to_string(), "memory".to_string())
            ])
        );
    }

    #[test]
    fn a_file_that_is_not_webassembly_is_rejected() {
        assert!(imports(b"MZ not wasm").is_err());
    }
}
