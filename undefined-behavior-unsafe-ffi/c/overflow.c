#include <limits.h>
#include <stdio.h>
#include <stdlib.h>

// x に 100 を足す。あふれたら -1 を返す（つもり）
int add_100(int x) {
    if (x + 100 < x) {  // あふれたら小さくなるはず、という調べ方
        return -1;
    }
    return x + 100;
}

int main(int argc, char **argv) {
    int x = argc > 1 ? atoi(argv[1]) : INT_MAX;
    printf("x = %d\n", x);
    printf("add_100(x) = %d\n", add_100(x));
    return 0;
}
