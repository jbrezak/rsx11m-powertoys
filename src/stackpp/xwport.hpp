// Stacklight's X11 window: the Canvas and the Input over the x11c shim.
#ifndef STACKPP_XWPORT_HPP
#define STACKPP_XWPORT_HPP
#include <rsx/reactor.h>
#include <rsx/timer.h>
#include "display.hpp"
#include <rsx/app.h>

class XwCanvas : public Canvas {
public:
    XwCanvas() : open_(false) {}
    ~XwCanvas();
    bool open(int w, int h);                 // false when the display cannot be opened (stage in stage())
    int stage() const { return stage_; }
    bool define(int color, const char *name);
    bool fill(int x, int y, int w, int h, int color);
    bool text(int x, int y, const char *s, int color);
    bool flush();
private:
    bool open_;
    int stage_;
};

// Server events as events: a key becomes a command (arrows and the letters of keys.c), an Expose is a Redraw, a close request is Close.  The
// server's data flag and the timer's tick flag are the two sources of one rsx::Reactor, as in rsx::TerminalInput.  Commands queue (16, in
// arrival order; when a burst fills the queue the newest commands are dropped, never an event flag); Redraw and Close are flags, so several
// exposes are one and a close is never lost to keyboard load.  The reactor clears a flag before it calls back, so the tick is remembered here
// until wait() has reported it.  Not copyable (the reactor holds this object's address).
class XwInput : public rsx::EventSource {
public:
    XwInput() : head_(0), count_(0), tick_(false), redraw_(false), close_(false), tk_(0), tt_(0), registered_(false) {}
    XwInput(const XwInput &) = delete;
    XwInput &operator=(const XwInput &) = delete;
    ~XwInput();
    bool open();
    int wait();
    bool command(rsx::Command &out);
    bool arm(int ms) { tick_ = false; return timer_.arm(ms); }
    bool stop() { tick_ = false; return timer_.stop(); }
private:
    typedef rsx::Reactor<2>::Callback Callback;
    bool drain();                             // takes every event the shim has
    void put(rsx::Command a);
    void onData() {}                          // a hint to look: wait() drains the shim
    void onTick() { tick_ = true; }
    rsx::Timer timer_;
    rsx::Reactor<2> reactor_;
    unsigned char queue_[16];
    int head_, count_;
    bool tick_, redraw_, close_;
    rsx::Size tk_, tt_;
    bool registered_;
};

#endif
