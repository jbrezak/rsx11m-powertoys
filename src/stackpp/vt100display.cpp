#include "vt100display.hpp"

namespace {
const int BOARD_ROW = 2, BOARD_COL = 30;      // top left of the board (1-based screen position)
const int NEXT_ROW = 4, NEXT_COL = 58;
const int valueRow[3] = {6, 9, 12};
// ReGIS colors 1..8 as ANSI background colors 41..47
const int ansi[10] = {0, 1, 2, 3, 4, 5, 6, 0, 7, 0};
}

Vt100Display::Vt100Display(Sink &s) : sink_(s), used_(0), failed_(false) {}

bool Vt100Display::failed() const { return failed_; }

// begin() hid the cursor; the terminal is given back the way it was found (attributes off, cursor shown, on the last line).
Vt100Display::~Vt100Display()
{
    if (failed_) return;
    used_ = 0;
    text("\033[0m\033[?25h");
    at(24, 1);
    flush();
}

void Vt100Display::put(char c)
{
    if (used_ == sizeof(buf_)) flush();
    buf_[used_++] = c;
}

void Vt100Display::text(const char *s) { while (*s) put(*s++); }

void Vt100Display::number(unsigned long n)
{
    char digits[11];
    int pos = sizeof(digits);
    do { digits[--pos] = (char)('0' + (int)(n % 10UL)); n /= 10UL; } while (n && pos);
    while (pos < (int)sizeof(digits)) put(digits[pos++]);
}

void Vt100Display::flush()
{
    if (used_ && !failed_ && !sink_.write(buf_, used_)) failed_ = true;
    used_ = 0;
}

void Vt100Display::at(int row, int col)
{
    text("\033["); number(row); put(';'); number(col); put('H');
}

void Vt100Display::paint(int row, int col, int color)
{
    at(row, col);
    if (color) { text("\033[4"); number(ansi[color]); put('m'); text("  "); text("\033[0m"); }
    else text("  ");
}

void Vt100Display::begin(bool reset)
{
    if (reset) { failed_ = false; used_ = 0; text("\033[0m\033[2J\033[?25l"); }     // clear, hide the cursor
}

void Vt100Display::end()
{
    at(24, 1);
    flush();
}

void Vt100Display::frame()
{
    at(2, 4); text("STACKLIGHT");
    at(5, 4); text("SCORE");
    at(8, 4); text("LEVEL");
    at(11, 4); text("ROWS");
    at(2, NEXT_COL); text("INCOMING");
    at(10, NEXT_COL); text("ARROWS  MOVE / TURN");
    at(11, NEXT_COL); text("SPACE   DROP");
    at(12, NEXT_COL); text("P / R   PAUSE / RESET");
    at(13, NEXT_COL); text("CTRL-L  REFRESH");
    at(14, NEXT_COL); text("Q       QUIT");
    for (int y = 0; y <= FIELD_H; ++y) {            // the outline: a column of bars at each side, a floor
        at(BOARD_ROW + y, BOARD_COL - 1); put('|');
        at(BOARD_ROW + y, BOARD_COL + 2 * FIELD_W); put('|');
    }
    at(BOARD_ROW + FIELD_H, BOARD_COL - 1);
    put('+');
    for (int x = 0; x < 2 * FIELD_W; ++x) put('-');
    put('+');
}

void Vt100Display::cell(int x, int y, int color) { paint(BOARD_ROW + y, BOARD_COL + 2 * x, color); }

void Vt100Display::clearNext()
{
    for (int y = 0; y < 4; ++y) { at(NEXT_ROW + y, NEXT_COL); text("        "); }
}

void Vt100Display::nextCell(int x, int y, int color) { paint(NEXT_ROW + y, NEXT_COL + 2 * x, color); }

void Vt100Display::value(Slot slot, unsigned long n)
{
    at(valueRow[slot], 4); text("          "); at(valueRow[slot], 4); number(n);
}

void Vt100Display::status(Status s)
{
    at(23, NEXT_COL); text("          ");
    if (s != Running) { at(23, NEXT_COL); text(s == Over ? "FIELD FULL" : "PAUSED"); }
}

Display *makeVt100Display(Sink &sink) { return new Vt100Display(sink); }
