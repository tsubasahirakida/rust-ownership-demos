#include <stddef.h>
#include <stdint.h>

// text(NUL 終端)の、空白で区切った単語の数を返す
size_t count_words(const char *text);

// values から len 個の合計を返す
int64_t sum_i32(const int32_t *values, size_t len);

// このライブラリの版を表す文字列を返す
const char *textstats_version(void);
