/* options_oracle.cpp - the C++ side of the options differential
 * (Phase 4).  Replays tests/stackrs/options_vectors.txt through the
 * real src/stackpp/options.cpp (the oracle the Rust port in
 * src/stackrs/src/options.rs mirrors) and prints the same trace
 * options_host.rs prints; run.sh diffs the two.  Any divergence
 * between the C++ original and the native Rust port is a diff line.
 *
 * This file only parses vectors and prints; it re-implements no
 * options logic - options.cpp is the oracle.
 *
 * THE ONE DOCUMENTED DEVIATION (R6b).  options.cpp's choose() returns
 * UseX11 for the X11 backend; the Rust port refuses X11 instead
 * ("/X11 is not built in this task") because this task does not build
 * the X11 backend (handoff R6b, deferred).  The parse phase below is
 * the pure oracle on every vector, X11 included; the choose phase
 * encodes the handoff decision - a UseX11 answer is reported as the
 * port's refusal - so the two traces stay comparable and a change on
 * either side of the deviation fails the diff.  The encoded strings
 * are the port's, verbatim from options.rs's REASON_X11.
 *
 * Build shape follows tests/stackrs/run.sh: clang++ -std=c++98
 * -pedantic -Wall -Wextra -Werror with the address and undefined
 * sanitizers. */
#include "options.hpp"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The port's refusal for X11 (options.rs REASON_X11, verbatim). */
static const char *X11_DEFERRED = "/X11 is not built in this task";

/* Decode the vector's line field: \t (backslash t) is a literal TAB;
 * a backslash before anything else stays a backslash. */
static void decode_line(const char *s, char *out, size_t cap)
{
    size_t i = 0;

    while (*s != '\0' && i + 1 < cap) {
        if (*s == '\\' && s[1] == 't') {
            out[i++] = '\t';
            s += 2;
        } else {
            out[i++] = *s++;
        }
    }
    out[i] = '\0';
}

static void emit(const char *echo, int ansi, int regis,
                 const Options &o, Choice c, const char *reason)
{
    printf("V %s %d %d\n", echo, ansi, regis);
    printf("P %d %s %s\n", (int)o.backend,
           o.error != 0 ? o.error : "-",
           o.bad[0] != '\0' ? o.bad : "-");
    printf("C %d %s\n", (int)c, reason != 0 ? reason : "-");
}

int main(int argc, char **argv)
{
    FILE *f;
    char line[512];
    char decoded[512];
    char *tab1, *tab2;
    int ansi, regis;

    if (argc < 2) {
        fprintf(stderr, "usage: options_oracle VECTORFILE\n");
        return 2;
    }
    f = fopen(argv[1], "r");
    if (f == NULL) {
        fprintf(stderr, "options_oracle: cannot open %s\n", argv[1]);
        return 2;
    }
    while (fgets(line, (int)sizeof(line), f) != NULL) {
        size_t n = strlen(line);
        const char *body;
        char echo[512];

        while (n > 0 && (line[n - 1] == '\n' || line[n - 1] == '\r'))
            line[--n] = '\0';
        if (n == 0 || line[0] == '#')
            continue;

        /* <line>\t<ansi>\t<regis>: two TABs minimum */
        tab1 = strchr(line, '\t');
        if (tab1 == NULL) {
            fprintf(stderr, "options_oracle: bad vector '%s'\n", line);
            return 1;
        }
        tab2 = strchr(tab1 + 1, '\t');
        if (tab2 == NULL) {
            fprintf(stderr, "options_oracle: bad vector '%s'\n", line);
            return 1;
        }
        *tab1 = '\0';
        *tab2 = '\0';
        ansi = atoi(tab1 + 1);
        regis = atoi(tab2 + 1);

        body = line;
        if (strcmp(body, "NULL") == 0) {
            /* the null pointer: a task run without a command line */
            Options o = parseOptions(NULL);
            const char *reason = NULL;
            Choice c = choose(o, ansi != 0, regis != 0, &reason);
            if (c == UseX11) {         /* the R6b encoding, see above */
                c = Refuse;
                reason = X11_DEFERRED;
            }
            emit("(null)", ansi, regis, o, c, reason);
            continue;
        }
        decode_line(body, decoded, sizeof(decoded));
        if (decoded[0] == '\0') {
            /* the empty line: parseOptions sees "" and gives the default */
            Options o = parseOptions("");
            const char *reason = NULL;
            Choice c = choose(o, ansi != 0, regis != 0, &reason);
            if (c == UseX11) {         /* the R6b encoding, see above */
                c = Refuse;
                reason = X11_DEFERRED;
            }
            emit("(empty)", ansi, regis, o, c, reason);
            continue;
        }
        {
            Options o = parseOptions(decoded);
            const char *reason = NULL;
            Choice c = choose(o, ansi != 0, regis != 0, &reason);
            if (c == UseX11) {         /* the R6b encoding, see above */
                c = Refuse;
                reason = X11_DEFERRED;
            }
            /* echo the decoded line verbatim (spaces and tabs included) */
            strcpy(echo, decoded);
            emit(echo, ansi, regis, o, c, reason);
        }
    }
    fclose(f);
    return 0;
}
