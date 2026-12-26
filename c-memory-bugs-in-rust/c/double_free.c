#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    char *name = malloc(6);  // ヒープに6バイト確保する
    if (name == NULL) {
        return 1;
    }
    strcpy(name, "hello");  // 5文字と終端の 0 で6バイトを写す
    char *alias = name;      // 写るのはアドレスだけ
    free(name);
    fprintf(stderr, "1回目の free の後\n");
    free(alias);             // 同じ場所をもう一度解放する
    fprintf(stderr, "2回目の free の後\n");
    return 0;
}
