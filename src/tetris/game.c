#include "game.h"

#include <string.h>

/* Each low nibble describes the top row, with its low bit at the left. */
static const unsigned short shapes[PIECES][4] = {
    {0x00f0, 0x4444, 0x0f00, 0x2222},
    {0x0071, 0x0226, 0x0470, 0x0322},
    {0x0074, 0x0622, 0x0170, 0x0223},
    {0x0066, 0x0066, 0x0066, 0x0066},
    {0x0036, 0x0462, 0x0360, 0x0231},
    {0x0072, 0x0262, 0x0270, 0x0232},
    {0x0063, 0x0264, 0x0630, 0x0132}
};

int gmshap(int piece, int rotation, int x, int y)
{
    return (shapes[piece][rotation] >> (y * 4 + x)) & 1;
}

static int draw_piece(struct game *g)
{
    int i, j;
    unsigned char tmp;

    if (!g->remaining) {
        for (i = 0; i < PIECES; ++i)
            g->bag[i] = (unsigned char)i;
        for (i = PIECES - 1; i > 0; --i) {
            g->random = (1664525UL * g->random + 1013904223UL) & SCORE_MAX;
            j = (int)((g->random >> 16) % (unsigned long)(i + 1));
            tmp = g->bag[j];
            g->bag[j] = g->bag[i];
            g->bag[i] = tmp;
        }
        g->remaining = PIECES;
    }
    return g->bag[--g->remaining];
}

static int fits(const struct game *g, int x, int y, int rotation)
{
    int row, col, xx, yy;

    for (row = 0; row < 4; ++row) {
        for (col = 0; col < 4; ++col) {
            if (!gmshap(g->piece, rotation, col, row))
                continue;
            xx = x + col;
            yy = y + row;
            if (xx < 0 || xx >= FIELD_W || yy >= FIELD_H)
                return 0;
            if (yy >= 0 && g->field[yy][xx])
                return 0;
        }
    }
    return 1;
}

static void spawn(struct game *g)
{
    g->piece = g->next;
    g->next = draw_piece(g);
    g->rotation = 0;
    g->x = 3;
    g->y = -1;
    g->over = !fits(g, g->x, g->y, 0);
}

void gmstrt(struct game *g, unsigned long seed)
{
    memset(g, 0, sizeof(*g));
    g->random = seed & SCORE_MAX;
    g->next = draw_piece(g);
    spawn(g);
}

unsigned long gmlvl(const struct game *g)
{
    return g->lines / 10UL + 1UL;
}

int gmper(const struct game *g)
{
    unsigned long level = gmlvl(g);

    if (level >= 15)
        return 100;
    return 800 - 50 * ((int)level - 1);
}

static void add_score(struct game *g, unsigned long points)
{
    if (points > SCORE_MAX - g->score)
        g->score = SCORE_MAX;
    else
        g->score += points;
}

static void lock_piece(struct game *g)
{
    static const unsigned short points[] = {0, 100, 300, 500, 800};
    int row, col, dest, cleared;
    unsigned long level;

    for (row = 0; row < -g->y; ++row) {
        for (col = 0; col < 4; ++col) {
            if (gmshap(g->piece, g->rotation, col, row)) {
                g->over = 1;
                return;
            }
        }
    }
    for (row = 0; row < 4; ++row) {
        for (col = 0; col < 4; ++col) {
            if (gmshap(g->piece, g->rotation, col, row))
                g->field[g->y + row][g->x + col] =
                    (unsigned char)(g->piece + 1);
        }
    }

    dest = FIELD_H - 1;
    for (row = FIELD_H - 1; row >= 0; --row) {
        for (col = 0; col < FIELD_W && g->field[row][col]; ++col)
            ;
        if (col == FIELD_W)
            continue;
        if (dest != row)
            memcpy(g->field[dest], g->field[row], FIELD_W);
        --dest;
    }
    cleared = dest + 1;
    while (dest >= 0)
        memset(g->field[dest--], 0, FIELD_W);
    if (cleared) {
        level = gmlvl(g);
        add_score(g, level > SCORE_MAX / points[cleared]
                     ? SCORE_MAX : level * points[cleared]);
        if ((unsigned long)cleared > SCORE_MAX - g->lines)
            g->lines = SCORE_MAX;
        else
            g->lines += (unsigned long)cleared;
    }
    spawn(g);
}

void gmact(struct game *g, enum action action)
{
    static const int kicks[] = {0, -1, 1, -2, 2};
    int x, rotation, i;

    if (action == ACT_RESTART) {
        gmstrt(g, g->random);
        return;
    }
    if (!g->over && action == ACT_PAUSE)
        g->paused = !g->paused;
    if (g->paused || g->over)
        return;

    switch (action) {
    case ACT_LEFT:
    case ACT_RIGHT:
        x = g->x + (action == ACT_LEFT ? -1 : 1);
        if (fits(g, x, g->y, g->rotation))
            g->x = x;
        break;
    case ACT_TURN:
        rotation = (g->rotation + 1) % 4;
        for (i = 0; i < 5; ++i) {
            x = g->x + kicks[i];
            if (fits(g, x, g->y, rotation)) {
                g->x = x;
                g->rotation = rotation;
                break;
            }
        }
        break;
    case ACT_DROP:
        i = 0;
        while (fits(g, g->x, g->y + 1, g->rotation)) {
            ++g->y;
            ++i;
        }
        add_score(g, 2UL * (unsigned long)i);
        lock_piece(g);
        break;
    case ACT_SOFT:
    case ACT_TICK:
        if (fits(g, g->x, g->y + 1, g->rotation)) {
            ++g->y;
            if (action == ACT_SOFT)
                add_score(g, 1);
        } else {
            lock_piece(g);
        }
        break;
    default:
        break;
    }
}

void gmview(const struct game *g, unsigned char field[FIELD_H][FIELD_W])
{
    int row, col, x, y;

    memcpy(field, g->field, sizeof(g->field));
    if (g->over)
        return;
    for (row = 0; row < 4; ++row) {
        y = g->y + row;
        if (y < 0 || y >= FIELD_H)
            continue;
        for (col = 0; col < 4; ++col) {
            x = g->x + col;
            if (x >= 0 && x < FIELD_W &&
                gmshap(g->piece, g->rotation, col, row))
                field[y][x] = (unsigned char)(g->piece + 1);
        }
    }
}
