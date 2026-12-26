#include <stdio.h>

const char *greet(void) {
    char text[] = "hello";  // この配列は greet の中だけで有効
    return text;            // 関数を抜けると場所は再利用されることがある
}

int main(void) {
    printf("%s\n", greet());  // 未定義動作
    return 0;
}
