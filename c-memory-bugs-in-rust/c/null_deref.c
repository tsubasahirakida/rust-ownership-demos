#include <stdio.h>
#include <stddef.h>

struct User {
    int age;
};

static struct User alice = {30};

// 見つからなければ NULL を返す
struct User *find_user(int id) {
    if (id == 1) {
        return &alice;
    }
    return NULL;
}

int main(void) {
    struct User *user = find_user(2);
    fprintf(stderr, "検索した\n");
    printf("age = %d\n", user->age);  // NULL かどうかを調べていない
    return 0;
}
