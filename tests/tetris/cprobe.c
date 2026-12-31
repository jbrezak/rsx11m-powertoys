#include <limits.h>
#include <stdio.h>

int main(void)
{
    printf("CPROBE: char=%d int=%d long=%d\n", CHAR_BIT,
           (int)(CHAR_BIT * sizeof(int)), (int)(CHAR_BIT * sizeof(long)));
    return 0;
}
