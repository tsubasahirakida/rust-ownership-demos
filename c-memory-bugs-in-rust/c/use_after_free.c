#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    char *name = malloc(6);
    if (name == NULL) {
        return 1;
    }
    strcpy(name, "hello");  // 5文字と終端の 0 で6バイトを写す
    char *view = name;        // 同じ場所を指すポインタ
    free(name);               // 解放する

    char *other = malloc(6);  // 別の用途で確保する
    if (other == NULL) {
        return 1;
    }
    strcpy(other, "world");

    printf("view = %s\n", view);  // 解放済みの場所を読む
    free(other);
    return 0;
}
