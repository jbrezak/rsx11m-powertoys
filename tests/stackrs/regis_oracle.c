/* regis_oracle.c - the C side of the ReGIS writer differential (R6a).
 * Replays the same draw script as regis_host.rs through the shared C
 * module src/tetris/regis.c and prints the same trace: every byte the
 * sink receives (hex, one write per line), the rgbeg/rgend return
 * codes, and the largest single write.  run.sh diffs the two traces;
 * any divergence between the C writer and the native Rust port is a
 * diff line.
 *
 * The script mirrors tests/tetris/portable.c's test_regis (the fixture
 * sequence and the buffer-flush / failed-latch behaviour).  This file
 * only replays and prints; it re-implements no ReGIS logic - regis.c
 * is the oracle.
 *
 * Build shape follows tests/stackrs/run.sh: clang -std=c89 -pedantic
 * -Wall -Wextra -Werror with the address and undefined sanitizers. */
#include "regis.h"

#include <stdio.h>

struct capture {
    unsigned largest;
    int fail;
};

static struct capture cap;

static int capture_write(void *data, const char *bytes, unsigned size)
{
    struct capture *c = data;
    unsigned i;

    if (c->fail)
        return -1;
    if (size > c->largest)
        c->largest = size;
    printf("W %u:", size);
    for (i = 0; i < size; ++i)
        printf(" %02x", (unsigned)(unsigned char)bytes[i]);
    printf("\n");
    return 0;
}

int main(void)
{
    struct regis r;
    char long_text[600];
    int i;

    /* script 1: the fixture (portable.c test_regis case 1) */
    rginit(&r, capture_write, &cap);
    printf("beg %d\n", rgbeg(&r, 1));
    rgfill(&r, 1, 2, 3, 4, 3);
    rgfill(&r, 2, 3, 3, 4, 3);
    rgtxt(&r, 4, 6, "it's\x1b");
    printf("end %d\n", rgend(&r));
    printf("largest %u\n", cap.largest);

    /* script 2: the buffer flush + failed latch (case 2) */
    cap.fail = 1;
    cap.largest = 0;
    printf("beg2 %d\n", rgbeg(&r, 0));
    for (i = 0; i < 599; ++i)
        long_text[i] = 'x';
    long_text[599] = '\0';
    rgtxt(&r, 0, 0, long_text);
    printf("end2 %d\n", rgend(&r));
    printf("beg3 %d\n", rgbeg(&r, 0));
    cap.fail = 0;
    printf("beg4 %d\n", rgbeg(&r, 1));
    rgtxt(&r, 0, 0, long_text);
    printf("end3 %d\n", rgend(&r));
    printf("largest2 %u\n", cap.largest);
    return 0;
}