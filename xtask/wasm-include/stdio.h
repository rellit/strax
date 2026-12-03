/* Strax: <stdio.h> for building tree-sitter grammars to WebAssembly
   without a C library (cargo xtask build-grammars). Scanners print only
   debug output; tree-sitter's Wasm runtime has nowhere to send it, so
   printing does nothing. Formatting into buffers (snprintf) is left out on
   purpose: a scanner using it fails to compile instead of failing to load. */
#pragma once

typedef struct FILE FILE;
#define stdout ((FILE *)0)
#define stderr ((FILE *)0)

static inline int fprintf(FILE *stream, const char *format, ...) {
  (void)stream;
  (void)format;
  return 0;
}

static inline int printf(const char *format, ...) {
  (void)format;
  return 0;
}
