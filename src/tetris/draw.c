#include "draw.h"

#include <string.h>

#define BOARD_X 291
#define BOARD_Y 40
#define CELL_W 22
#define CELL_H 19

static const unsigned colors[] = {0, 1, 2, 3, 4, 5, 6, 8};

static void value(struct regis *r, unsigned y, unsigned long n)
{
    char digits[11];
    int pos = sizeof(digits) - 1;

    digits[pos] = '\0';
    do {
        digits[--pos] = (char)('0' + n % 10UL);
        n /= 10UL;
    } while (n && pos);
    rgfill(r, 42, y, 230, 23, 0);
    rgtxt(r, 42, y, digits + pos);
}

static void frame(struct regis *r)
{
    rgpal(r);
    rgtxt(r, 42, 48, "STACKLIGHT");
    rgtxt(r, 42, 112, "SCORE");
    rgtxt(r, 42, 192, "LEVEL");
    rgtxt(r, 42, 272, "ROWS");
    rgtxt(r, 557, 52, "INCOMING");
    rgtxt(r, 557, 217, "ARROWS   MOVE / TURN");
    rgtxt(r, 557, 243, "SPACE    DROP");
    rgtxt(r, 557, 269, "P / R    PAUSE / RESET");
    rgtxt(r, 557, 295, "CTRL-L   REFRESH");
    rgtxt(r, 557, 321, "Q / CTRL-C  QUIT");
    rgfill(r, BOARD_X - 1, BOARD_Y - 1,
            FIELD_W * CELL_W + 2, FIELD_H * CELL_H + 2, 9);
    rgfill(r, BOARD_X, BOARD_Y, FIELD_W * CELL_W, FIELD_H * CELL_H, 0);
}

int drfrm(struct display *d, struct regis *r, const struct game *g)
{
    unsigned char field[FIELD_H][FIELD_W];
    int x, y, cell, status;

    gmview(g, field);
    status = g->over ? 2 : g->paused;
    if (d->valid && g->lines == d->lines && g->score == d->score &&
        g->next == d->next && status == d->status &&
        memcmp(field, d->field, sizeof(field)) == 0)
        return 0;

    rgbeg(r, !d->valid);
    if (!d->valid)
        frame(r);
    for (y = 0; y < FIELD_H; ++y) {
        for (x = 0; x < FIELD_W; ++x) {
            cell = field[y][x];
            if (d->valid ? cell != d->field[y][x] : cell != 0)
                rgfill(r, BOARD_X + x * CELL_W, BOARD_Y + y * CELL_H,
                        CELL_W - 1, CELL_H - 1, colors[cell]);
        }
    }
    if (!d->valid || g->next != d->next) {
        rgfill(r, 557, 82, 88, 76, 0);
        for (y = 0; y < 4; ++y)
            for (x = 0; x < 4; ++x)
                if (gmshap(g->next, 0, x, y))
                    rgfill(r, 557 + x * CELL_W, 82 + y * CELL_H,
                            CELL_W - 1, CELL_H - 1, colors[g->next + 1]);
    }
    if (!d->valid || g->score != d->score)
        value(r, 138, g->score);
    if (!d->valid || g->lines != d->lines) {
        value(r, 218, gmlvl(g));
        value(r, 298, g->lines);
    }
    if (!d->valid || status != d->status) {
        rgfill(r, 557, 375, 230, 24, 0);
        if (status)
            rgtxt(r, 557, 375, status == 2 ? "FIELD FULL" : "PAUSED");
    }
    if (rgend(r)) {
        d->valid = 0;
        return -1;
    }

    memcpy(d->field, field, sizeof(field));
    d->score = g->score;
    d->lines = g->lines;
    d->next = g->next;
    d->status = status;
    d->valid = 1;
    return 0;
}
