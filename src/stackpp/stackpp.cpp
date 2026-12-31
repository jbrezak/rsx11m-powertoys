// Stacklight in C++: one task.  -DSTACKPP_NO_X11 leaves the X11 window out (the "stackvt" target: no X11 sources, no X11 libraries).  The command line says which display (/VT, /REGIS, /X11); a Session owns the I/O and the display of the
// run, the loop is the one of stack.c (play.cpp).
#include <stdio.h>
#include <rsx/args.h>
#include <rsx/unique_ptr.h>

#include "options.hpp"
#include "play.hpp"
#include "session.hpp"

Session::~Session() {}

int main()
{
    char line[84];
    rsx::commandLine(line);
    Options options = parseOptions(line);
#ifdef STACKPP_NO_X11
    if (options.error) { printf("STACK++: %s %s (use /VT or /REGIS)\n", options.error, options.bad); return 1; }
#else
    if (options.error) { printf("STACK++: %s %s (use /VT, /REGIS or /X11)\n", options.error, options.bad); return 1; }
#endif

    const char *why = 0;
    int failed = 0;
    {
        // Everything the run holds is the session's; it is gone before anything is printed (the X11 transport shares LUN 1 with stdio).
#ifdef STACKPP_NO_X11
        rsx::UniquePtr<Session> session(makeTerminalSession(options, &why));
#else
        rsx::UniquePtr<Session> session(options.backend == Options::X11 ? makeX11Session(&why) : makeTerminalSession(options, &why));
#endif
        if (session) {
            failed = !playGame(session->input(), session->display(), session->seed()).ok();
            if (failed) why = options.backend == Options::X11 ? "X11 or timer operation failed" : "Terminal or timer operation failed";
        } else failed = 1;
    }
    if (failed) { printf("STACK++: %s\n", why ? why : "failed"); return 1; }
    return 0;
}
