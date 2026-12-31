// Stacklight in an X11 window: pixels instead of terminal cells.
#ifndef STACKPP_X11DISPLAY_HPP
#define STACKPP_X11DISPLAY_HPP
#include "display.hpp"

class X11Display : public Display {
public:
    enum { CELL = 16, WIDTH = 450, HEIGHT = 360, BOARD_X = 150, BOARD_Y = 20, NEXT_X = 330, NEXT_Y = 60 };

    explicit X11Display(Canvas &canvas);
    ~X11Display();
    void begin(bool reset);
    void end();
    void frame();
    void cell(int x, int y, int color);
    void clearNext();
    void nextCell(int x, int y, int color);
    void value(Slot slot, unsigned long n);
    void status(Status s);
    bool failed() const;

private:
    void box(int x, int y, int w, int h, int color);
    void label(int x, int y, const char *s, int color);
    Canvas &c_;
    bool failed_;
};

#endif
