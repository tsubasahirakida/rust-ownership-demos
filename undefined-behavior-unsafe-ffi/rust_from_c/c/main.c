#include <stdio.h>
#include "rust_from_c.h"

int main(void) {
    printf("score_add = %u\n", score_add(72, 85));
    printf("score_count_chars = %zu\n", score_count_chars("所有権"));
    return 0;
}
