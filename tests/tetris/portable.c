#include "draw.h"
#include "keys.h"
#include "regis.h"

#include <assert.h>
#include <stdio.h>
#include <string.h>

struct capture {
    char bytes[2048];
    unsigned used, largest;
    int fail;
};

static int capture_write(void *data, const char *bytes, unsigned size)
{
    struct capture *c = data;

    if (c->fail)
        return -1;
    assert(size <= sizeof(c->bytes) - c->used);
    memcpy(c->bytes + c->used, bytes, size);
    c->used += size;
    if (size > c->largest)
        c->largest = size;
    return 0;
}

static void test_game(void)
{
    struct game g, other;
    int p, r, x, y, cells, seen;

    for (p = 0; p < PIECES; ++p) {
        for (r = 0; r < 4; ++r) {
            cells = 0;
            for (y = 0; y < 4; ++y)
                for (x = 0; x < 4; ++x)
                    cells += gmshap(p, r, x, y);
            assert(cells == 4);
        }
    }
    gmstrt(&g, 42);
    gmstrt(&other, 42);
    assert(g.piece == other.piece && g.next == other.next);
    seen = 0;
    for (p = 0; p < PIECES; ++p)
        seen |= 1 << g.bag[p];
    assert(seen == 127);
    assert(gmper(&g) == 800);
    for (p = 0; p < FIELD_W; ++p)
        gmact(&g, ACT_LEFT);
    x = g.x;
    gmact(&g, ACT_LEFT);
    assert(g.x == x);
    gmact(&g, ACT_PAUSE);
    y = g.y;
    gmact(&g, ACT_TICK);
    assert(g.y == y);
    gmact(&g, ACT_PAUSE);
    gmact(&g, ACT_SOFT);
    assert(g.y == y + 1 && g.score == 1);
    p = g.next;
    gmact(&g, ACT_DROP);
    assert(g.piece == p && g.score > 1);
    gmact(&g, ACT_RESTART);
    assert(g.score == 0 && !g.paused && !g.over);

    g.piece = 3;
    g.rotation = 0;
    g.x = 3;
    g.y = 17;
    g.lines = 9;
    for (y = 18; y < FIELD_H; ++y)
        for (x = 0; x < FIELD_W; ++x)
            g.field[y][x] = (unsigned char)(x != 4 && x != 5);
    gmact(&g, ACT_DROP);
    assert(g.lines == 11 && g.score == 302);
    assert(gmlvl(&g) == 2 && gmper(&g) == 750);
    for (y = 0; y < FIELD_H; ++y)
        for (x = 0; x < FIELD_W; ++x)
            assert(g.field[y][x] == 0);

    g.piece = 3;
    g.x = 3;
    g.y = -1;
    g.field[1][4] = 1;
    gmact(&g, ACT_TICK);
    assert(g.over);
}

static void test_keys(void)
{
    int state = 0;

    assert(kybyte(&state, 27) == ACT_NONE);
    assert(kybyte(&state, '[') == ACT_NONE);
    assert(kybyte(&state, 'D') == ACT_LEFT);
    assert(kybyte(&state, 27) == ACT_NONE);
    assert(kybyte(&state, 'O') == ACT_NONE);
    assert(kybyte(&state, 'A') == ACT_TURN);
    assert(kybyte(&state, 'D') == ACT_RIGHT);
    assert(kybyte(&state, 12) == ACT_REFRESH);
    assert(kybyte(&state, 27) == ACT_NONE);
    assert(kybyte(&state, '[') == ACT_NONE);
    assert(kybyte(&state, 3) == ACT_QUIT);
    assert(state == 0);
}

static void test_regis(void)
{
    struct capture c = {{0}, 0, 0, 0};
    struct regis r;
    static const char fixture[] =
        "\033\\\033P1pW(R)S(E)W(I3)P[1,2]F(V[+2][,+3][-2][,-3])"
        "P[2,3]F(V[+2][,+3][-2][,-3])W(I7)P[4,6]T'it''s?'\033\\";
    char long_text[600];

    rginit(&r, capture_write, &c);
    assert(rgbeg(&r, 1) == 0);
    rgfill(&r, 1, 2, 3, 4, 3);
    rgfill(&r, 2, 3, 3, 4, 3);
    rgtxt(&r, 4, 6, "it's\033");
    assert(rgend(&r) == 0);
    assert(c.used == sizeof(fixture) - 1);
    assert(memcmp(c.bytes, fixture, c.used) == 0);

    memset(long_text, 'x', sizeof(long_text) - 1);
    long_text[sizeof(long_text) - 1] = '\0';
    c.fail = 1;
    assert(rgbeg(&r, 0) == 0);
    rgtxt(&r, 0, 0, long_text);
    assert(rgend(&r) == -1);
    assert(rgbeg(&r, 0) == -1);
    c.fail = 0;
    assert(rgbeg(&r, 1) == 0);
    rgtxt(&r, 0, 0, long_text);
    assert(rgend(&r) == 0);
    assert(c.largest == sizeof(r.bytes));
}

static void test_display(void)
{
    struct capture c = {{0}, 0, 0, 0};
    struct regis r;
    struct display d;
    struct game g;
    unsigned initial;

    memset(&d, 0, sizeof(d));
    gmstrt(&g, 42);
    rginit(&r, capture_write, &c);
    assert(drfrm(&d, &r, &g) == 0);
    initial = c.used;
    assert(initial > 0);
    assert(drfrm(&d, &r, &g) == 0);
    assert(c.used == initial);

    gmact(&g, ACT_RIGHT);
    c.fail = 1;
    assert(drfrm(&d, &r, &g) == -1);
    assert(!d.valid && c.used == initial);
    c.fail = 0;
    c.used = 0;
    assert(drfrm(&d, &r, &g) == 0);
    assert(d.valid && c.used >= initial);

    c.used = 0;
    gmact(&g, ACT_LEFT);
    assert(drfrm(&d, &r, &g) == 0);
    assert(c.used > 0 && c.used < initial);
}

int main(void)
{
    test_game();
    test_keys();
    test_regis();
    test_display();
    puts("Portable ReGIS tests PASS");
    return 0;
}
