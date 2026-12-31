// The startup switches: /VT (the default), /REGIS, /X11.  A switch may be shortened to its first letter.
#ifndef STACKPP_OPTIONS_HPP
#define STACKPP_OPTIONS_HPP

struct Options {
    enum Backend { Vt, Regis, X11 };
    Backend backend;
    const char *error;                // 0, or what is wrong with the command line
    char bad[12];                     // the switch that was not understood
    Options() : backend(Vt), error(0) { bad[0] = 0; }
};

// LINE is what the MCR command line holds ("STACKPP /REGIS"); it may be empty.
Options parseOptions(const char *line);

enum Choice { UseVt, UseRegis, UseX11, Refuse };

// What to build for the terminal: ANSI says it understands escape sequences, REGIS that ReGIS is enabled.
// REASON is set when the answer is Refuse.
Choice choose(const Options &o, bool ansi, bool regis, const char **reason);

#endif
