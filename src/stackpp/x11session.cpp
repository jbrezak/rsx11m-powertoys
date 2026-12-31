// The X11 session: the window (XwCanvas), the server events and the clock (XwInput) and the pixel display.  Nothing may print while the window
// is open: stdio and the X11 transport share LUN 1, so the caller reports after the session is gone.
#include <rsx/timer.h>
#include <rsx/unique_ptr.h>
#include "session.hpp"
#include "x11display.hpp"
#include "xwport.hpp"

namespace {

class X11Session : public Session {
public:
    bool open(const char **why)
    {
        if (!canvas_.open(X11Display::WIDTH, X11Display::HEIGHT)) { *why = "cannot open the X display (SET DISPLAY in X11CTL)"; return false; }
        if (!input_.open()) { *why = "timer setup failed"; return false; }
        display_.reset(makeX11Display(canvas_));
        if (!display_) { *why = "out of memory"; return false; }
        return true;
    }
    rsx::EventSource &input() { return input_; }
    Display &display() { return *display_; }
    unsigned long seed() { return rsx::Timer::seed(); }

private:
    XwCanvas canvas_;                               // closed last
    XwInput input_;
    rsx::UniquePtr<Display> display_;               // gone first
};

}   // namespace

Session *makeX11Session(const char **why)
{
    rsx::UniquePtr<X11Session> s(new X11Session);
    if (!s || !s->open(why)) return 0;
    return s.release();
}
