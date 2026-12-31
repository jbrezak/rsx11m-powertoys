#ifndef POWTOY_GAME_H
#define POWTOY_GAME_H

#define FIELD_W 10
#define FIELD_H 20
#define PIECES 7
#define SCORE_MAX 4294967295UL

enum action {
    ACT_NONE, ACT_LEFT, ACT_RIGHT, ACT_TURN, ACT_SOFT, ACT_DROP,
    ACT_PAUSE, ACT_RESTART, ACT_REFRESH, ACT_QUIT, ACT_TICK
};

struct game {
    unsigned char field[FIELD_H][FIELD_W];
    unsigned char bag[PIECES];
    int remaining;
    unsigned long random;
    unsigned long score;
    unsigned long lines;
    int piece, next, rotation, x, y;
    int paused, over;
};

void gmstrt(struct game *, unsigned long);
void gmact(struct game *, enum action);
void gmview(const struct game *, unsigned char [FIELD_H][FIELD_W]);
int gmshap(int, int, int, int);
unsigned long gmlvl(const struct game *);
int gmper(const struct game *);

#endif
