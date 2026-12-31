#ifndef POWTOY_RSXTTY_H
#define POWTOY_RSXTTY_H

#define TTY_KEY 1
#define TTY_TICK 2

int ttopen(void);
int ttpost(void);
int ttget(unsigned char *);
int ttput(void *, const char *, unsigned);
int ttarm(int);
int ttstop(void);
int ttwait(void);
void ttclos(void);
unsigned long ttseed(void);

#endif
