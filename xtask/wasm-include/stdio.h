/* Strax: <stdio.h> for building tree-sitter grammars to WebAssembly
   without a C library (cargo xtask build-grammars). Scanners print only
   debug output; tree-sitter's Wasm runtime has nowhere to send it, so
   printing does nothing. Formatting into buffers (snprintf) is left out on
   purpose: a scanner using it fails to compile instead of failing to load. */
#pragma once

typedef struct FILE FILE;
#define stdout ((FILE *)0)
#define stderr ((FILE *)0)

/* Macros rather than functions: clang turns a call of fprintf with a plain
   string into a call of fwrite, which the runtime does not have
   (tree-sitter-swift). */
#define fprintf(stream, ...) ((void)(stream), 0)
#define printf(...) 0
