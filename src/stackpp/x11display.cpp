#include "x11display.hpp"

namespace {
const int BG = 0, FRAME = 9, TEXT = 8;
// the piece colors are the ReGIS numbers the game and Scene use
const char *const names[10] = {"black", "blue", "red", "green", "magenta", "cyan", "yellow", "gray70", "white", "gray40"};
const int valueY[3] = {90, 150, 210};
}

X11Display::X11Display(Canvas &canvas) : c_(canvas), failed_(false) {}

X11Display::~X11Display() {}

bool X11Display::failed() const { return failed_; }

void X11Display::box(int x, int y, int w, int h, int color) { if (!c_.fill(x, y, w, h, color)) failed_ = true; }

void X11Display::label(int x, int y, const char *s, int color) { if (!c_.text(x, y, s, color)) failed_ = true; }

void X11Display::begin(bool reset)
{
    if (!reset) return;
    failed_ = false;
    for (int i = 0; i < 10; ++i) if (!c_.define(i, names[i])) failed_ = true;
    box(0, 0, WIDTH, HEIGHT, BG);
}

void X11Display::end() { if (!c_.flush()) failed_ = true; }

void X11Display::frame()
{
    label(10, 20, "STACKLIGHT", TEXT);
    label(10, 70, "SCORE", TEXT);
    label(10, 130, "LEVEL", TEXT);
    label(10, 190, "ROWS", TEXT);
    label(NEXT_X, 40, "INCOMING", TEXT);
    label(NEXT_X, 160, "ARROWS  MOVE / TURN", TEXT);
    label(NEXT_X, 180, "SPACE   DROP", TEXT);
    label(NEXT_X, 200, "P / R   PAUSE / RESET", TEXT);
    label(NEXT_X, 220, "CTRL-L  REFRESH", TEXT);
    label(NEXT_X, 240, "Q       QUIT", TEXT);
    box(BOARD_X - 2, BOARD_Y - 2, 10 * CELL + 4, 20 * CELL + 4, FRAME);     // the outline, then the black field in it
    box(BOARD_X, BOARD_Y, 10 * CELL, 20 * CELL, BG);
}

void X11Display::cell(int x, int y, int color)
{
    if (color) box(BOARD_X + CELL * x, BOARD_Y + CELL * y, CELL - 1, CELL - 1, color);
    else box(BOARD_X + CELL * x, BOARD_Y + CELL * y, CELL, CELL, BG);
}

void X11Display::clearNext() { box(NEXT_X, NEXT_Y, 4 * CELL, 4 * CELL, BG); }

void X11Display::nextCell(int x, int y, int color) { box(NEXT_X + CELL * x, NEXT_Y + CELL * y, CELL - 1, CELL - 1, color); }

void X11Display::value(Slot slot, unsigned long n)
{
    char digits[11];
    int pos = sizeof(digits) - 1;
    digits[pos] = 0;
    do { digits[--pos] = (char)('0' + (int)(n % 10UL)); n /= 10UL; } while (n && pos);
    box(10, valueY[slot] - 16, 130, 22, BG);
    label(10, valueY[slot], digits + pos, TEXT);
}

void X11Display::status(Status s)
{
    box(NEXT_X, 300, 110, 22, BG);
    if (s != Running) label(NEXT_X, 316, s == Over ? "FIELD FULL" : "PAUSED", TEXT);
}

Display *makeX11Display(Canvas &canvas) { return new X11Display(canvas); }
