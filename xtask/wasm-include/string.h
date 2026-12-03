/* Strax: <string.h> for building tree-sitter grammars to WebAssembly
   without a C library (cargo xtask build-grammars). The declared functions
   are imports that tree-sitter's Wasm runtime provides
   (tree-sitter src/wasm-stdlib/imports.txt); strchr is not among them and
   is defined here. */
#pragma once

#include <stddef.h>

void *memchr(const void *s, int c, size_t n);
int memcmp(const void *a, const void *b, size_t n);
void *memcpy(void *restrict d, const void *restrict s, size_t n);
void *memmove(void *d, const void *s, size_t n);
void *memset(void *d, int c, size_t n);
int strcmp(const char *a, const char *b);
size_t strlen(const char *s);
char *strncat(char *restrict d, const char *restrict s, size_t n);
int strncmp(const char *a, const char *b, size_t n);
char *strncpy(char *restrict d, const char *restrict s, size_t n);

static inline char *strchr(const char *s, int c) {
  for (;; s++) {
    if (*s == (char)c) return (char *)s;
    if (*s == 0) return 0;
  }
}
