#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    for (int i = 0; i < 1000; i++) {
        char *buf = malloc(1024);  // ヒープに1KB確保する
        if (buf == NULL) {
            return 1;
        }
        memset(buf, 'a', 1024);    // 使う
        // free(buf); を書き忘れている
    }
    puts("done");
    return 0;
}
