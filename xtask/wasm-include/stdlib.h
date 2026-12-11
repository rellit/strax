/* Strax: <stdlib.h> for building tree-sitter grammars to WebAssembly
   without a C library (cargo xtask build-grammars). The allocation functions
   are imports that tree-sitter's Wasm runtime provides
   (tree-sitter src/wasm-stdlib/imports.txt). */
#pragma once

#include <stddef.h>

void *malloc(size_t size);
void *calloc(size_t count, size_t size);
void *realloc(void *pointer, size_t size);
void free(void *pointer);

/* Traps; tree-sitter then abandons the parse. */
#define abort() __builtin_trap()

/* Traps like abort (tree-sitter-swift exits when it cannot allocate). */
#define exit(code) __builtin_trap()
