#include <stddef.h>
#include <stdint.h>

size_t c_clamp_slice(int32_t *values, size_t len, int32_t lo, int32_t hi) {
    if (values == NULL || len == 0 || lo > hi) {
        return 0;
    }

    size_t changed = 0;
    for (size_t i = 0; i < len; i++) {
        if (values[i] < lo) {
            values[i] = lo;
            changed++;
        } else if (values[i] > hi) {
            values[i] = hi;
            changed++;
        }
    }
    return changed;
}
