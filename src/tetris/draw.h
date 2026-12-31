#ifndef POWTOY_DRAW_H
#define POWTOY_DRAW_H

#include "game.h"
#include "regis.h"

struct display {
    unsigned char field[FIELD_H][FIELD_W];
    unsigned long score, lines;
    int next, status, valid;
};

int drfrm(struct display *, struct regis *, const struct game *);

#endif
