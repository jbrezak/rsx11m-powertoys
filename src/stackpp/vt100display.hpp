#ifndef STACKPP_VT100DISPLAY_HPP
#define STACKPP_VT100DISPLAY_HPP
#include "display.hpp"

// Any ANSI terminal: a board cell is two blanks in a background colour.
class Vt100Display : public Display {
public:
    explicit Vt100Display(Sink &sink);
    void begin(bool reset);
    void end();
    void frame();
    void cell(int x, int y, int color);
    void clearNext();
    void nextCell(int x, int y, int color);
    void value(Slot slot, unsigned long n);
    void status(Status s);
    bool failed() const;
    ~Vt100Display();                              // shows the cursor again and leaves it on the last line
private:
    void put(char c);
    void text(const char *s);
    void number(unsigned long n);
    void at(int row, int col);
    void paint(int row, int col, int color);
    void flush();
    Sink &sink_;
    char buf_[160];
    unsigned used_;
    bool failed_;
};

#endif
