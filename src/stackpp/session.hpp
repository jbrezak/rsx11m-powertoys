// One run's I/O: the keys and clock the game reads, the display it draws on, and what both stand on (a terminal and its probe, or an X11
// window).  A Session is built by a factory, owns everything it needs and gives it all back in its destructor, in the reverse order of
// construction, on every path out (RSXTL ownership: the display dies before the input, the input before the device).
#ifndef STACKPP_SESSION_HPP
#define STACKPP_SESSION_HPP
#include "display.hpp"
#include <rsx/app.h>
#include "options.hpp"

class Session {
public:
    virtual ~Session();                        // key function (stackpp.cpp)
    virtual rsx::EventSource &input() = 0;
    virtual Display &display() = 0;
    virtual unsigned long seed() = 0;
};

// A terminal session (/VT or /REGIS): opens the terminal, asks the driver what it is, builds the display that fits.  Null with WHY set when the
// terminal cannot be used.  termsession.cpp
Session *makeTerminalSession(const Options &options, const char **why);

#ifndef STACKPP_NO_X11
// An X11 window session (/X11): opens the window and the timer, builds the pixel display.  Null with WHY set when the display cannot be opened.
// x11session.cpp
Session *makeX11Session(const char **why);
#endif

#endif
