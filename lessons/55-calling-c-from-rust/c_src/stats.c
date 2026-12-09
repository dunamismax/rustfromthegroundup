#include "stats.h"

#include <stdlib.h>
#include <string.h>

int64_t c_weighted_sum(const int32_t *values, size_t len) {
    if (values == NULL || len == 0) {
        return 0;
    }

    int64_t total = 0;
    for (size_t i = 0; i < len; i++) {
        int64_t weight = (int64_t)(i + 1);
        total += (int64_t)values[i] * weight;
    }
    return total;
}

void c_summarize(const int32_t *values, size_t len, StatsSummary *out) {
    if (out == NULL) {
        return;
    }
    out->count = 0;
    out->sum = 0;
    if (values == NULL || len == 0) {
        return;
    }

    int64_t total = 0;
    for (size_t i = 0; i < len; i++) {
        total += (int64_t)values[i];
    }
    out->count = len;
    out->sum = total;
}

size_t c_count_char(const char *text, unsigned char target) {
    if (text == NULL) {
        return 0;
    }

    size_t count = 0;
    for (size_t i = 0; text[i] != '\0'; i++) {
        if ((unsigned char)text[i] == target) {
            count++;
        }
    }
    return count;
}

char *c_repeat_greeting(const char *name, size_t times) {
    if (name == NULL || times == 0 || times > 16) {
        return NULL;
    }

    const char *prefix = "Hello, ";
    const size_t prefix_len = 7;
    const size_t name_len = strlen(name);
    const size_t unit_len = prefix_len + name_len + 1; /* "Hello, " + name + "!" */

    if (name_len > 1024) {
        return NULL;
    }

    /* `times` copies separated by `times - 1` single spaces, plus trailing NUL. */
    const size_t total_len = (unit_len * times) + (times - 1);
    char *buf = (char *)malloc(total_len + 1);
    if (buf == NULL) {
        return NULL;
    }

    size_t pos = 0;
    for (size_t i = 0; i < times; i++) {
        if (i > 0) {
            buf[pos++] = ' ';
        }
        memcpy(buf + pos, prefix, prefix_len);
        pos += prefix_len;
        memcpy(buf + pos, name, name_len);
        pos += name_len;
        buf[pos++] = '!';
    }
    buf[pos] = '\0';
    return buf;
}

void c_free_string(char *ptr) {
    free(ptr);
}
