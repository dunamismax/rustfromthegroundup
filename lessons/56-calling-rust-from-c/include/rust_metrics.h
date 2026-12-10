#ifndef RUST_METRICS_H
#define RUST_METRICS_H

#include <stddef.h>
#include <stdint.h>

typedef struct {
    size_t bytes;
    size_t words;
    size_t lines;
} TextMetrics;

/* Returns 0 on success, -1 if out is NULL, -2 on signed 64-bit overflow. */
int32_t rust_add_checked(int64_t a, int64_t b, int64_t *out);

/* Returns 0 on success, -1 if text/out is NULL, -2 if text is not UTF-8. */
int32_t rust_text_metrics(const char *text, TextMetrics *out);

/* Allocates a NUL-terminated badge string on Rust's heap; free with rust_free_string. */
char *rust_format_badge(const char *name, uint32_t level);

/* Frees a string returned by rust_format_badge (NULL is a safe no-op). */
void rust_free_string(char *ptr);

#endif
