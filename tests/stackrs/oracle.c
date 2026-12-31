/* oracle.c - the C side of the stackrs host differential: replays
 * tests/stackrs/vectors.txt through the shared C modules (src/tetris/
 * game.c, keys.c) and prints the same trace the Rust logic tier
 * prints (logic_host.rs).  run.sh diffs the two traces; any
 * divergence between the C rules and the native Rust port is a diff
 * line.
 *
 * Build shape follows doc/stacklight-build.md's host check: clang
 * -std=c89 -pedantic -Wall -Wextra -Werror with the address and
 * undefined-behaviour sanitizers (tests/stackrs/run.sh carries the
 * command).  The C modules are the oracle: this file only parses
 * vectors and prints state, it re-implements no rules.
 */
#include "game.h"
#include "keys.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static struct game g;
static int key_state;

static void emit_dump(void)
{
    unsigned char view[FIELD_H][FIELD_W];
    int y, x;

    printf("D %lu %lu %lu %d %d %d %d %d %d %d %d\n",
           g.random, g.score, g.lines, g.remaining, g.piece, g.next,
           g.rotation, g.x, g.y, g.paused, g.over);
    printf("B");
    for (x = 0; x < PIECES; ++x)
        printf(" %u", (unsigned)g.bag[x]);
    printf("\n");
    gmview(&g, view);
    for (y = 0; y < FIELD_H; ++y) {
        printf("F");
        for (x = 0; x < FIELD_W; ++x)
            printf(" %u", (unsigned)g.field[y][x]);
        printf("\n");
    }
    for (y = 0; y < FIELD_H; ++y) {
        printf("V");
        for (x = 0; x < FIELD_W; ++x)
            printf(" %u", (unsigned)view[y][x]);
        printf("\n");
    }
}

static void emit_shapes(void)
{
    int p, r, x, y, cells;

    for (p = 0; p < PIECES; ++p) {
        for (r = 0; r < 4; ++r) {
            cells = 0;
            for (y = 0; y < 4; ++y)
                for (x = 0; x < 4; ++x)
                    cells += gmshap(p, r, x, y);
            printf("S %d %d %d\n", p, r, cells);
        }
    }
}

static long parse_long(const char *s)
{
    char *end;
    long v;

    v = strtol(s, &end, 10);
    if (end == s || *end != '\0') {
        fprintf(stderr, "oracle: bad number '%s'\n", s);
        exit(1);
    }
    return v;
}

static void set_field(const char *name, const char *value)
{
    long v = parse_long(value);

    if (strcmp(name, "piece") == 0)
        g.piece = (int)v;
    else if (strcmp(name, "next") == 0)
        g.next = (int)v;
    else if (strcmp(name, "rotation") == 0)
        g.rotation = (int)v;
    else if (strcmp(name, "x") == 0)
        g.x = (int)v;
    else if (strcmp(name, "y") == 0)
        g.y = (int)v;
    else if (strcmp(name, "paused") == 0)
        g.paused = (int)v;
    else if (strcmp(name, "over") == 0)
        g.over = (int)v;
    else if (strcmp(name, "remaining") == 0)
        g.remaining = (int)v;
    else if (strcmp(name, "score") == 0)
        g.score = (unsigned long)v;
    else if (strcmp(name, "lines") == 0)
        g.lines = (unsigned long)v;
    else if (strcmp(name, "random") == 0)
        g.random = (unsigned long)v;
    else {
        fprintf(stderr, "oracle: unknown field '%s'\n", name);
        exit(1);
    }
}

static int action_of(const char *name)
{
    if (strcmp(name, "LEFT") == 0)
        return ACT_LEFT;
    if (strcmp(name, "RIGHT") == 0)
        return ACT_RIGHT;
    if (strcmp(name, "TURN") == 0)
        return ACT_TURN;
    if (strcmp(name, "SOFT") == 0)
        return ACT_SOFT;
    if (strcmp(name, "DROP") == 0)
        return ACT_DROP;
    if (strcmp(name, "PAUSE") == 0)
        return ACT_PAUSE;
    if (strcmp(name, "RESTART") == 0)
        return ACT_RESTART;
    if (strcmp(name, "REFRESH") == 0)
        return ACT_REFRESH;
    if (strcmp(name, "QUIT") == 0)
        return ACT_QUIT;
    if (strcmp(name, "TICK") == 0)
        return ACT_TICK;
    if (strcmp(name, "NONE") == 0)
        return ACT_NONE;
    fprintf(stderr, "oracle: unknown action '%s'\n", name);
    exit(1);
}

int main(int argc, char **argv)
{
    char line[512];
    char *tok[32];
    int ntok;
    char *p;
    FILE *f;
    int i, y, x;

    if (argc != 2) {
        fprintf(stderr, "usage: oracle <vectors>\n");
        return 2;
    }
    f = fopen(argv[1], "r");
    if (!f) {
        fprintf(stderr, "oracle: cannot open %s\n", argv[1]);
        return 2;
    }
    while (fgets(line, sizeof(line), f)) {
        /* split on spaces/tabs */
        ntok = 0;
        p = line;
        while (*p == ' ' || *p == '\t')
            ++p;
        while (*p != '\0' && *p != '\n' && *p != '\r' && ntok < 32) {
            tok[ntok++] = p;
            while (*p != '\0' && *p != ' ' && *p != '\t' &&
                   *p != '\n' && *p != '\r')
                ++p;
            if (*p != '\0') {
                *p = '\0';
                ++p;
            }
        }
        if (ntok == 0 || strcmp(tok[0], "#") == 0)
            continue;
        if (strcmp(tok[0], "seed") == 0) {
            if (ntok != 2) {
                fprintf(stderr, "oracle: seed needs one number\n");
                return 1;
            }
            gmstrt(&g, (unsigned long)parse_long(tok[1]));
            key_state = 0;
            emit_dump();
        } else if (strcmp(tok[0], "dump") == 0) {
            emit_dump();
        } else if (strcmp(tok[0], "shapes") == 0) {
            emit_shapes();
        } else if (strcmp(tok[0], "set") == 0) {
            if (ntok != 3) {
                fprintf(stderr, "oracle: set needs a name and a number\n");
                return 1;
            }
            set_field(tok[1], tok[2]);
        } else if (strcmp(tok[0], "setfield") == 0) {
            if (ntok != 4) {
                fprintf(stderr, "oracle: setfield needs y x value\n");
                return 1;
            }
            y = (int)parse_long(tok[1]);
            x = (int)parse_long(tok[2]);
            i = (int)parse_long(tok[3]);
            if (y < 0 || y >= FIELD_H || x < 0 || x >= FIELD_W) {
                fprintf(stderr, "oracle: setfield out of range\n");
                return 1;
            }
            g.field[y][x] = (unsigned char)i;
        } else if (strcmp(tok[0], "act") == 0) {
            if (ntok != 2) {
                fprintf(stderr, "oracle: act needs one name\n");
                return 1;
            }
            gmact(&g, action_of(tok[1]));
            emit_dump();
        } else if (strcmp(tok[0], "key") == 0) {
            for (i = 1; i < ntok; ++i) {
                unsigned char byte = (unsigned char)strtol(tok[i], NULL, 16);
                int action = kybyte(&key_state, byte);

                printf("K %02x %d %d\n", byte, action, key_state);
            }
        } else {
            fprintf(stderr, "oracle: unknown directive '%s'\n", tok[0]);
            return 1;
        }
    }
    fclose(f);
    return 0;
}
