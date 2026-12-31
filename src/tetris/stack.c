#include <stdio.h>

#include "draw.h"
#include "keys.h"
#include "rsxtty.h"

static struct game game;
static struct regis graphics;
static struct display display;

static int play(void)
{
    int events, redraw, keys = 0;
    unsigned char byte;
    enum action action;

    static const char clear[] = "\033[2J\033[H";

    if (ttput(0, clear, sizeof(clear) - 1) ||
        drfrm(&display, &graphics, &game) || ttpost() || ttarm(gmper(&game)))
        return -1;
    for (;;) {
        events = ttwait();
        if (events < 0)
            return -1;
        redraw = 0;
        if (events & TTY_KEY) {
            if (ttget(&byte))
                return -1;
            action = kybyte(&keys, byte);
            redraw = action != ACT_NONE;
            if (action == ACT_QUIT)
                return 0;
            if (action == ACT_PAUSE || action == ACT_RESTART) {
                if (ttstop())
                    return -1;
                events &= ~TTY_TICK;
                gmact(&game, action);
                if (!game.paused && !game.over && ttarm(gmper(&game)))
                    return -1;
            } else if (action == ACT_REFRESH) {
                display.valid = 0;
            } else {
                gmact(&game, action);
            }
            if (game.over) {
                if (ttstop())
                    return -1;
                events &= ~TTY_TICK;
            }
            if (ttpost())
                return -1;
        }
        if (events & TTY_TICK) {
            redraw = 1;
            if (ttstop())
                return -1;
            gmact(&game, ACT_TICK);
            if (!game.paused && !game.over && ttarm(gmper(&game)))
                return -1;
        }
        if (redraw && drfrm(&display, &graphics, &game))
            return -1;
    }
}

int main(void)
{
    int failed;

    failed = ttopen();
    if (failed) {
        if (failed == -2)
            puts("STACK: The terminal must have ReGIS enabled");
        else
            puts("STACK: Terminal setup failed");
        return 1;
    }
    gmstrt(&game, ttseed());
    rginit(&graphics, ttput, 0);
    failed = play();
    ttclos();
    if (failed) {
        puts("STACK: Terminal or timer operation failed");
        return 1;
    }
    return 0;
}
