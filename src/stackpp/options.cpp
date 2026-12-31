#include "options.hpp"

namespace {

char upper(char c) { return c >= 'a' && c <= 'z' ? (char)(c - 'a' + 'A') : c; }

// SWITCH (after the slash) is a prefix of NAME, at least MIN letters
bool matches(const char *sw, const char *name, int min)
{
    int n = 0;
    while (sw[n] && sw[n] != ' ' && sw[n] != '/' && sw[n] != '=' && sw[n] != '\t') {
        if (!name[n] || upper(sw[n]) != name[n]) return false;
        ++n;
    }
    return n >= min;
}

}

Options parseOptions(const char *line)
{
    Options o;
    bool chosen = false;
    for (const char *p = line; p && *p; ++p) {
        if (*p != '/') continue;
        ++p;
        Options::Backend b;
        if (matches(p, "VT", 1)) b = Options::Vt;
        else if (matches(p, "REGIS", 1)) b = Options::Regis;
#ifndef STACKPP_NO_X11
        else if (matches(p, "X11", 1)) b = Options::X11;
#endif
        else {
            if (!o.error) {
                o.error = "unknown switch";
                int n = 0;
                o.bad[n++] = '/';
                while (p[n - 1] && p[n - 1] != ' ' && p[n - 1] != '/' && n < 11) { o.bad[n] = upper(p[n - 1]); ++n; }
                o.bad[n] = 0;
            }
            continue;
        }
        if (chosen && b != o.backend && !o.error) o.error = "only one of /VT, /REGIS and /X11";
        o.backend = b;
        chosen = true;
    }
    return o;
}

Choice choose(const Options &o, bool ansi, bool regis, const char **reason)
{
    *reason = 0;
    switch (o.backend) {
    case Options::X11:
        return UseX11;
    case Options::Regis:
        if (!regis) { *reason = "/REGIS needs a ReGIS terminal (SET /REGIS=TI: or a VT125, VT240, VT330, VT340)"; return Refuse; }
        return UseRegis;
    default:
        if (!ansi) { *reason = "this terminal is not an ANSI (VT100 or later) terminal"; return Refuse; }
        return UseVt;
    }
}
