#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int *data = malloc(3 * sizeof *data);  // int 3個分を確保する
    if (data == NULL) {
        return 1;
    }
    data[0] = 72;
    int *first = &data[0];                 // 先頭の要素を指す

    int *bigger = realloc(data, 1000 * sizeof *data);  // 広げる
    if (bigger == NULL) {
        free(data);
        return 1;
    }
    // ここから data と first は使えない。場所が変わらなくても未定義動作
    (void)first;
    printf("%d\n", bigger[0]);
    free(bigger);
    return 0;
}
