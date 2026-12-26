#include <stdlib.h>
#include <string.h>

int main(void) {
    char *s1 = malloc(6);    // ヒープに6バイト確保する
    if (s1 == NULL) {
        return 1;
    }
    strcpy(s1, "hello");     // 確保した場所に文字列を書く
    char *s2 = s1;           // 写るのはアドレスだけ。指す先は同じ
    free(s1);                // バッファを解放する
    free(s2);                // 同じバッファをもう一度解放する（未定義動作）
    return 0;
}
