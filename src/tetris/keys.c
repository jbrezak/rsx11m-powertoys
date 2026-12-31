#include "keys.h"

enum action kybyte(int *state, unsigned char byte)
{
    if (byte == 3) {
        *state = 0;
        return ACT_QUIT;
    }
    if (byte == 27) {
        *state = 1;
        return ACT_NONE;
    }
    if (*state == 1 && (byte == '[' || byte == 'O')) {
        *state = 2;
        return ACT_NONE;
    }
    if (*state == 2) {
        if (byte >= 0x20 && byte <= 0x3f) {
            *state = 3;
            return ACT_NONE;
        }
        *state = 0;
        switch (byte) {
        case 'A': return ACT_TURN;
        case 'B': return ACT_SOFT;
        case 'C': return ACT_RIGHT;
        case 'D': return ACT_LEFT;
        default: return ACT_NONE;
        }
    }
    if (*state == 3) {
        if (byte < 0x20 || byte > 0x3f)
            *state = 0;
        return ACT_NONE;
    }
    *state = 0;
    switch (byte) {
    case 'a': case 'A': return ACT_LEFT;
    case 'd': case 'D': return ACT_RIGHT;
    case 'w': case 'W': return ACT_TURN;
    case 's': case 'S': return ACT_SOFT;
    case 'p': case 'P': return ACT_PAUSE;
    case 'r': case 'R': return ACT_RESTART;
    case 'q': case 'Q': return ACT_QUIT;
    case ' ': return ACT_DROP;
    case 12: return ACT_REFRESH;
    default: return ACT_NONE;
    }
}
