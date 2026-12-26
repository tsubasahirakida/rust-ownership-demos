#include "textstats.h"

size_t count_words(const char *text) {
    size_t count = 0;
    int in_word = 0;
    for (const char *p = text; *p != '\0'; p++) {  // NUL が来るまで読む
        if (*p == ' ') {
            in_word = 0;
        } else if (!in_word) {
            in_word = 1;
            count++;
        }
    }
    return count;
}

int64_t sum_i32(const int32_t *values, size_t len) {
    int64_t total = 0;
    for (size_t i = 0; i < len; i++) {
        total += values[i];
    }
    return total;
}

const char *textstats_version(void) {
    return "0.1.0";
}
