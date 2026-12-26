#include <limits.h>
#include <stdio.h>

// 足す前に、あふれるかどうかを調べる
int add_100(int x) {
    if (x > INT_MAX - 100) {
        return -1;
    }
    return x + 100;
}

int main(void) {
    printf("add_100(INT_MAX) = %d\n", add_100(INT_MAX));
    return 0;
}
