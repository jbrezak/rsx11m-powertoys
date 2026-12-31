#include "regisdisplay.hpp"

namespace {
const unsigned BOARD_X = 291, BOARD_Y = 40, CELL_W = 22, CELL_H = 19;
const unsigned NEXT_X = 557, NEXT_Y = 82;
const unsigned valueY[3] = {138, 218, 298};
}

// The cursor hidden by begin() is shown again, on the last line, when the display goes away.
RegisDisplay::~RegisDisplay()
{
    static const char restore[] = "\033[?25h\033[24;1H";
    if (!failed_) sink_.write(restore, sizeof(restore) - 1);
}

RegisDisplay::RegisDisplay(Sink &s) : sink_(s), failed_(false)
{
    rginit(&r_, sink, this);
}

int RegisDisplay::sink(void *self, const char *bytes, unsigned count)
{
    return static_cast<RegisDisplay *>(self)->sink_.write(bytes, count) ? 0 : -1;
}

// A fresh start also clears the text plane: whatever the terminal showed (the login text) would otherwise sit under the
// picture, and a terminal that repaints text over graphics (RSXTERM after Ctrl-L) would then show another picture.
void RegisDisplay::begin(bool reset)
{
    static const char clear[] = "\033[0m\033[2J\033[H\033[?25l";      // also hides the text cursor: it would blink over the picture
    if (reset) sink_.write(clear, sizeof(clear) - 1);
    rgbeg(&r_, reset);
}

void RegisDisplay::end() { failed_ = rgend(&r_) != 0; }

bool RegisDisplay::failed() const { return failed_; }

void RegisDisplay::frame()
{
    rgpal(&r_);
    rgtxt(&r_, 42, 48, "STACKLIGHT");
    rgtxt(&r_, 42, 112, "SCORE");
    rgtxt(&r_, 42, 192, "LEVEL");
    rgtxt(&r_, 42, 272, "ROWS");
    rgtxt(&r_, 557, 52, "INCOMING");
    rgtxt(&r_, 557, 217, "ARROWS   MOVE / TURN");
    rgtxt(&r_, 557, 243, "SPACE    DROP");
    rgtxt(&r_, 557, 269, "P / R    PAUSE / RESET");
    rgtxt(&r_, 557, 295, "CTRL-L   REFRESH");
    rgtxt(&r_, 557, 321, "Q / CTRL-C  QUIT");
    rgfill(&r_, BOARD_X - 1, BOARD_Y - 1, FIELD_W * CELL_W + 2, FIELD_H * CELL_H + 2, 9);
    rgfill(&r_, BOARD_X, BOARD_Y, FIELD_W * CELL_W, FIELD_H * CELL_H, 0);
}

void RegisDisplay::cell(int x, int y, int color)
{
    rgfill(&r_, BOARD_X + x * CELL_W, BOARD_Y + y * CELL_H, CELL_W - 1, CELL_H - 1, color);
}

void RegisDisplay::clearNext() { rgfill(&r_, NEXT_X, NEXT_Y, 88, 76, 0); }

void RegisDisplay::nextCell(int x, int y, int color)
{
    rgfill(&r_, NEXT_X + x * CELL_W, NEXT_Y + y * CELL_H, CELL_W - 1, CELL_H - 1, color);
}

void RegisDisplay::value(Slot slot, unsigned long n)
{
    char digits[11];
    int pos = sizeof(digits) - 1;
    digits[pos] = '\0';
    do { digits[--pos] = (char)('0' + (int)(n % 10UL)); n /= 10UL; } while (n && pos);
    rgfill(&r_, 42, valueY[slot], 230, 23, 0);
    rgtxt(&r_, 42, valueY[slot], digits + pos);
}

void RegisDisplay::status(Status s)
{
    rgfill(&r_, 557, 375, 230, 24, 0);
    if (s != Running)
        rgtxt(&r_, 557, 375, s == Over ? "FIELD FULL" : "PAUSED");
}

Display *makeRegisDisplay(Sink &sink) { return new RegisDisplay(sink); }
