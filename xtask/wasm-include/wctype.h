/* Strax: <wctype.h> for building tree-sitter grammars to WebAssembly
   without a C library (cargo xtask build-grammars). All functions are
   imports that tree-sitter's Wasm runtime provides
   (tree-sitter src/wasm-stdlib/imports.txt). */
#pragma once

#include <stdint.h>

typedef uint32_t wint_t;

int iswalnum(wint_t c);
int iswalpha(wint_t c);
int iswblank(wint_t c);
int iswdigit(wint_t c);
int iswlower(wint_t c);
int iswpunct(wint_t c);
int iswspace(wint_t c);
int iswupper(wint_t c);
int iswxdigit(wint_t c);
wint_t towlower(wint_t c);
wint_t towupper(wint_t c);
