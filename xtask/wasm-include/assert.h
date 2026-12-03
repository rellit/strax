/* Strax: <assert.h> for building tree-sitter grammars to WebAssembly
   without a C library (cargo xtask build-grammars). Assertions are left out,
   as with NDEBUG. */
#pragma once

#define assert(condition) ((void)0)
#define static_assert _Static_assert
