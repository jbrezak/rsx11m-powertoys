// The terminal session: rsx::TtyEvents (the terminal, its read decoded into commands, and its clock), the probe that says what the terminal is,
// and the Display class that fits it.  The sink is the session's own base: nothing sits between the game and the terminal.
#include <rsx/terminal.h>
#include <rsx/tty_events.h>
#include <rsx/unique_ptr.h>
#include "session.hpp"

extern "C" {
#include "keys.h"
}

namespace {

// keys.c's escape decoder as the terminal's decoder: a half-received arrow is no command, CTRL-L is a redraw.
rsx::Command decodeKey(int *state, unsigned char byte)
{
    enum action a = kybyte(state, byte);
    if (a == ACT_REFRESH) return rsx::RedrawCommand;
    return a == ACT_NONE ? rsx::NoCommand : (rsx::Command)a;
}

// "NAME terminals are not supported (WHY)" in a buffer that outlives the session; the freestanding library has no snprintf.
const char *refusal(const char *name, const char *why)
{
    static char text[120];
    unsigned n = 0;
    const char *parts[] = {name, " terminals are not supported (", why, ")"};
    for (unsigned i = 0; i < 4; i++)
        for (const char *p = parts[i]; *p && n < sizeof(text) - 1; ) text[n++] = *p++;
    text[n] = 0;
    return text;
}

class TerminalSession : public Session, public Sink {
public:
    TerminalSession() : events_(decodeKey) {}
    ~TerminalSession();
    bool open(const Options &options, const char **why);

    // Session
    rsx::EventSource &input() { return events_; }
    Display &display() { return *display_; }
    unsigned long seed() { return events_.tty().seed(); }
    // Sink
    bool write(const char *bytes, unsigned count) { return events_.tty().write(bytes, count); }

private:
    rsx::TtyEvents events_;                         // destroyed last: detaches the terminal
    rsx::UniquePtr<rsx::Terminal> terminal_;        // then the probe
    rsx::UniquePtr<Display> display_;               // the display first (declaration order is construction order)
};

TerminalSession::~TerminalSession() {}

bool TerminalSession::open(const Options &options, const char **why)
{
    if (!events_.open()) { *why = "Terminal setup failed"; return false; }
    terminal_.reset(rsx::Terminal::probe(events_.tty()));
    if (!terminal_) { *why = "Terminal setup failed"; return false; }
    const char *r = 0;
    switch (choose(options, terminal_->ansi(), terminal_->regis(), &r)) {
    case UseRegis: display_.reset(makeRegisDisplay(*this)); break;
    case UseVt: display_.reset(makeVt100Display(*this)); break;
    default: break;
    }
    if (!display_) {
        *why = refusal(terminal_->name(), r ? r : "no display for it");
        return false;
    }
    return true;
}

}   // namespace

Session *makeTerminalSession(const Options &options, const char **why)
{
    rsx::UniquePtr<TerminalSession> s(new TerminalSession);
    if (!s || !s->open(options, why)) return 0;
    return s.release();
}
