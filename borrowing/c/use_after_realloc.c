// realloc の後で古いポインタを使う。コンパイルできることを確かめるだけで、実行しない
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int *data = malloc(3 * sizeof *data);
    if (data == NULL) {
        return 1;
    }
    data[0] = 72;
    int *first = &data[0];

    int *bigger = realloc(data, 1000 * sizeof *data);
    if (bigger == NULL) {
        free(data);
        return 1;
    }
    printf("%d\n", *first);  // 未定義動作
    free(bigger);
    return 0;
}
