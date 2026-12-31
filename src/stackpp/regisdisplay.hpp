#ifndef STACKPP_REGISDISPLAY_HPP
#define STACKPP_REGISDISPLAY_HPP
#include "display.hpp"

extern "C" {
#include "regis.h"
}

class RegisDisplay : public Display {
public:
    explicit RegisDisplay(Sink &sink);
    ~RegisDisplay();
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
    static int sink(void *self, const char *bytes, unsigned count);
    Sink &sink_;
    struct regis r_;
    bool failed_;
};

#endif
