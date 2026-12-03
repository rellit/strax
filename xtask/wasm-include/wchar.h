/* Strax: <wchar.h> for building tree-sitter grammars to WebAssembly
   without a C library (cargo xtask build-grammars). Scanners include it for
   wchar_t and the wide-character classes only. */
#pragma once

#include <stddef.h>
#include <wctype.h>
