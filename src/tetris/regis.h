#ifndef POWTOY_REGIS_H
#define POWTOY_REGIS_H

typedef int (*rg_sink)(void *, const char *, unsigned);

struct regis {
    rg_sink write;
    void *context;
    unsigned used;
    int failed;
    int color;
    char bytes[512];
};

void rginit(struct regis *, rg_sink, void *);
int rgbeg(struct regis *, int);
int rgend(struct regis *);
void rgpal(struct regis *);
void rgfill(struct regis *, unsigned, unsigned, unsigned, unsigned, unsigned);
void rgtxt(struct regis *, unsigned, unsigned, const char *);

#endif
