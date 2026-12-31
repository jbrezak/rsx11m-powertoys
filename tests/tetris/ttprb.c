#include <stdio.h>

#include "regis.h"
#include "rsxtty.h"

static struct regis probe;

int main(void)
{
    static const char pass[] = "\r\nTTPRB: PASS\r\n";
    unsigned char key;
    int events, failed = 1, step;

    if (ttopen())
        return 1;
    rginit(&probe, ttput, 0);
    rgbeg(&probe, 1);
    rgpal(&probe);
    rgfill(&probe, 48, 48, 95, 65, 3);
    rgtxt(&probe, 48, 131, "ReGIS probe. Watch four squares appear.");
    if (rgend(&probe) || ttpost() || ttarm(500))
        goto done;
    for (step = 0; step < 4; ) {
        events = ttwait();
        if (events < 0)
            goto done;
        if (events & TTY_KEY) {
            if (ttget(&key) || key == 3 || ttpost())
                goto done;
        }
        if (events & TTY_TICK) {
            if (ttstop())
                goto done;
            rgbeg(&probe, 0);
            rgfill(&probe, 48 + 25 * step, 170, 20, 20, 5);
            if (rgend(&probe))
                goto done;
            ++step;
            if (step < 4 && ttarm(500))
                goto done;
        }
    }
    failed = 0;

done:
    ttclos();
    if (!failed)
        puts(pass);
    return failed;
}
