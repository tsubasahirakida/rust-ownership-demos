#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    int *scores = malloc(3 * sizeof *scores);  // int（ここでは4バイト）3個分
    if (scores == NULL) {
        return 1;
    }
    scores[0] = 72;
    scores[1] = 85;
    scores[2] = 90;

    int index = argc > 1 ? atoi(argv[1]) : 3;  // 引数があれば整数に変換。有効なのは 0〜2
    scores[index] = 100;                       // 範囲の外に書く
    printf("scores[%d] = %d\n", index, scores[index]);

    free(scores);
    return 0;
}
