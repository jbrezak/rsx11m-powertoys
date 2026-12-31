// The C side of the X11 window shim (rsx11m-tools tools/rsxlib/x11/x11c.mac).  Names are six characters.
#ifndef STACKPP_X11C_H
#define STACKPP_X11C_H

extern "C" {
int xcopen(int w, int h, const char *title);      // 0, or the stage that failed
int xcdef(int color, const char *name);           // 0 or -1
int xcfill(int x, int y, int w, int h, int color);
int xctext(int x, int y, const char *s, int color);
int xcflsh(void);
int xcpoll(void);                                  // 0 none; 0100000+char key; 0200000 expose; 0300000 close; -1 lost
int xcclos(void);
}

enum { XC_KEY = 0400, XC_EXPOSE = 01000, XC_CLOSE = 01400, XC_TYPE = 03400 };   // the type in bits 8-10, a key char in the low byte; never negative
enum { XC_DATA_EFN = 10 };                          // XREFN: the server sent something

#endif
