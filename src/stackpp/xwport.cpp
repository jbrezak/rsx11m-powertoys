#include <rsxsys.h>
#include "x11c.h"
#include "xwport.hpp"

extern "C" {
#include "keys.h"
}

XwCanvas::~XwCanvas() { if (open_) xcclos(); }

bool XwCanvas::open(int w, int h)
{
    stage_ = xcopen(w, h, "STACK++");
    open_ = stage_ == 0;
    return open_;
}

bool XwCanvas::define(int color, const char *name) { return xcdef(color, name) == 0; }
bool XwCanvas::fill(int x, int y, int w, int h, int color) { return xcfill(x, y, w, h, color) == 0; }
bool XwCanvas::text(int x, int y, const char *s, int color) { return xctext(x, y, s, color) == 0; }
bool XwCanvas::flush() { return xcflsh() == 0; }

void XwInput::put(rsx::Command a)
{
    if (count_ < (int)sizeof(queue_)) { queue_[(head_ + count_) % sizeof(queue_)] = (unsigned char)a; ++count_; }
}

bool XwInput::drain()
{
    for (;;) {
        int e = xcpoll();
        if (e < 0) return false;
        if (!e) return true;
        switch (e & XC_TYPE) {
        case XC_KEY: {
            int c = e & 0377;
            static const enum action arrows[] = {ACT_TURN, ACT_SOFT, ACT_RIGHT, ACT_LEFT};     // the shim's codes 1..4: up, down, right, left
            if (c >= 1 && c <= 4) { put(arrows[c - 1]); break; }
            int state = 0;
            enum action a = kybyte(&state, (unsigned char)c);
            if (a == ACT_REFRESH) redraw_ = true;
            else if (a != ACT_NONE) put(a);
            break;
        }
        case XC_EXPOSE: redraw_ = true; break;
        case XC_CLOSE: close_ = true; break;
        }
    }
}

bool XwInput::open()
{
    if (!timer_.open())
        return false;
    if (registered_)
        return true;
    rsx::Status s = reactor_.add(rsx::EventFlagRef(XC_DATA_EFN), Callback::method<&XwInput::onData>(this), &tk_);
    if (s.ok())
        s = reactor_.add(rsx::EventFlagRef(rsx::Timer::EFN), Callback::method<&XwInput::onTick>(this), &tt_);
    if (!s.ok()) {
        reactor_.remove(tk_);                 // a source that was never added is refused: harmless
        reactor_.remove(tt_);
        return false;
    }
    registered_ = true;
    return true;
}

XwInput::~XwInput()
{
    if (registered_) {
        reactor_.remove(tk_);
        reactor_.remove(tt_);
    }
}

int XwInput::wait()
{
    if (!registered_)
        return -1;
    for (;;) {
        if (!drain()) return -1;
        int events = 0;
        if (count_) events |= Commands;
        if (tick_) { events |= Tick; tick_ = false; }
        if (redraw_) { events |= Redraw; redraw_ = false; }
        if (close_) { events |= Close; close_ = false; }
        if (events) return events;
        rsx::Result<rsx::Size> r = reactor_.runOnce(true);    // returns when either flag is set; the callbacks only note it
        if (!r.ok()) return -1;
    }
}

bool XwInput::command(rsx::Command &out)
{
    if (!count_) return false;
    out = queue_[head_];
    head_ = (head_ + 1) % sizeof(queue_);
    --count_;
    return true;
}
