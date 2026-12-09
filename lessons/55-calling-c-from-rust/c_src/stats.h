#ifndef COURSE_STATS_H
#define COURSE_STATS_H

#include <stddef.h>
#include <stdint.h>

typedef struct {
    size_t count;
    int64_t sum;
} StatsSummary;

int64_t c_weighted_sum(const int32_t *values, size_t len);
void c_summarize(const int32_t *values, size_t len, StatsSummary *out);
size_t c_count_char(const char *text, unsigned char target);
char *c_repeat_greeting(const char *name, size_t times);
void c_free_string(char *ptr);

#endif
