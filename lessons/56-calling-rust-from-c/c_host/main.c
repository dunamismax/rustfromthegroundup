#include "rust_metrics.h"

#include <inttypes.h>
#include <limits.h>
#include <stdio.h>

int main(void) {
    int64_t sum = 0;
    int32_t rc = rust_add_checked(19, 23, &sum);
    if (rc != 0 || sum != 42) {
        fprintf(stderr, "unexpected rust_add_checked result: rc=%d sum=%" PRId64 "\n", rc, sum);
        return 1;
    }
    printf("C called rust_add_checked(19, 23): rc=%d sum=%" PRId64 "\n", rc, sum);

    int32_t ov = rust_add_checked(INT64_MAX, 1, &sum);
    if (ov != -2) {
        fprintf(stderr, "expected overflow code -2, got %d\n", ov);
        return 1;
    }
    printf("C called rust_add_checked(MAX, 1): rc=%d\n", ov);

    TextMetrics metrics = {0, 0, 0};
    const char *sample = "Hello from C\nlinking Rust\n";
    int32_t mrc = rust_text_metrics(sample, &metrics);
    if (mrc != 0 || metrics.words != 5 || metrics.lines != 2) {
        fprintf(stderr, "unexpected metrics: rc=%d words=%zu lines=%zu\n", mrc, metrics.words, metrics.lines);
        return 1;
    }
    printf(
        "C called rust_text_metrics: bytes=%zu words=%zu lines=%zu\n",
        metrics.bytes,
        metrics.words,
        metrics.lines
    );

    char *badge = rust_format_badge("Ada", 7);
    if (badge == NULL) {
        fprintf(stderr, "rust_format_badge returned NULL\n");
        return 1;
    }
    printf("C received Rust badge: %s\n", badge);

    /* Rust allocated `badge`, so Rust must free it via `rust_free_string`. */
    rust_free_string(badge);
    return 0;
}
