#include <stddef.h>
#include <stdlib.h>
#include <string.h>

char *c_ascii_upper_copy(const char *input) {
    if (input == NULL) {
        return NULL;
    }

    size_t len = strlen(input);
    char *out = (char *)malloc(len + 1);
    if (out == NULL) {
        return NULL;
    }

    for (size_t i = 0; i < len; i++) {
        unsigned char ch = (unsigned char)input[i];
        if (ch >= 'a' && ch <= 'z') {
            out[i] = (char)(ch - ('a' - 'A'));
        } else {
            out[i] = (char)ch;
        }
    }
    out[len] = '\0';
    return out;
}

void c_release_buffer(char *ptr) {
    free(ptr);
}
