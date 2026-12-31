// The screen as the game sees it.  Backends turn these calls into bytes for a Sink.
#ifndef STACKPP_DISPLAY_HPP
#define STACKPP_DISPLAY_HPP

extern "C" {
#include "game.h"
}

class Sink {
public:
    virtual ~Sink();                                          // key function
    virtual bool write(const char *bytes, unsigned count) = 0;
};

class Display {
public:
    enum Slot { Score, Level, Rows };
    enum Status { Running, Paused, Over };

    virtual ~Display();                                       // key function
    virtual void begin(bool reset) = 0;                       // start a frame; RESET: the screen is not known
    virtual void end() = 0;                                   // send it
    virtual void frame() = 0;                                 // the fixed labels and the board outline
    virtual void cell(int x, int y, int color) = 0;           // board cell, color 0 is empty
    virtual void clearNext() = 0;
    virtual void nextCell(int x, int y, int color) = 0;       // cell of the incoming piece, x and y in 0..3
    virtual void value(Slot slot, unsigned long n) = 0;
    virtual void status(Status s) = 0;
    virtual bool failed() const = 0;                          // a write was refused
};

// Where an X11 window's pixels go: rectangles and text in pixels, colours by number.  The shim that talks to the
// X server implements it on the target; the host tests record the calls.
class Canvas {
public:
    virtual ~Canvas();                                                   // key function (scene.cpp)
    virtual bool define(int color, const char *name) = 0;                // color N is the X color NAME ("red", "#ff8000")
    virtual bool fill(int x, int y, int w, int h, int color) = 0;
    virtual bool text(int x, int y, const char *s, int color) = 0;       // baseline at Y
    virtual bool flush() = 0;                                            // send what was queued
};

// One factory per backend, each in its own module: the task builder can put a backend in an overlay segment,
// and the autoload vector of the factory brings it in.  Only one backend is alive at a time (the overlays share
// their memory); virtual calls go straight through the vtable and do not load anything.
Display *makeVt100Display(Sink &sink);       // vt100display.cpp
Display *makeRegisDisplay(Sink &sink);       // regisdisplay.cpp
Display *makeX11Display(Canvas &canvas);     // x11display.cpp

// Draws what changed between the game and the last frame.
class Scene {
public:
    explicit Scene(Display &d) : d_(d), valid_(false), score_(0), lines_(0), next_(0), status_(0) {}
    void invalidate();                                        // the screen is not what we drew (CTRL-L)
    bool draw(const struct game &g);                          // false when the display failed
private:
    Display &d_;
    bool valid_;
    unsigned char field_[FIELD_H][FIELD_W];
    unsigned long score_, lines_;
    int next_, status_;
};

#endif
