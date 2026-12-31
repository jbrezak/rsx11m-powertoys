# stackpp: Stacklight in C++

The game in `../tetris` with its display and keyboard as classes.  The game rules (`game.c`), the key decoder
(`keys.c`) and the ReGIS writer (`regis.c`) are the C files of the C version, unchanged.

| Class | File | Job |
|---|---|---|
| `Sink` | `display.hpp` | where bytes go (the terminal; a buffer in the host tests) |
| `Display` | `display.hpp` | what the game draws: cells, the next piece, values, status |
| `Scene` | `scene.cpp` | compares the game with what is on the screen and draws the difference |
| `RegisDisplay` | `regisdisplay.cpp` | VT240/VT340 ReGIS graphics |
| `Vt100Display` | `vt100display.cpp` | any ANSI terminal (VT100 and later): two-character coloured cells |
| `X11Display` | `x11display.cpp` | an X11 window: 16 pixel cells as rectangles, labels and values as text, through a `Canvas` |
| `Canvas` | `display.hpp` | rectangles and text in pixels; `XwCanvas` (`xwport.cpp`) implements it over the `x11c` MACRO-11 shim |
| `rsx::EventSource` | `rsx/app.h` (RSXTL) | whole events and the clock: `Commands` (decoded keys), `Tick`, `Redraw`, `Close`; `rsx::TtyEvents` is the terminal one (the escape decoder of `keys.c` is its decoder), `XwInput` (`xwport.cpp`) turns server events into commands, a redraw flag (expose) and a close flag |
| `rsx::FrameImpl`, `rsx::run` | `rsx/app.h` (RSXTL) | the handlers `onStart`, `onClose`, `onCommand`, `onRedraw`, `onTick`, `onPaint` (inline defaults for the ones a frame does not write), and a command map; `rsx::run` calls them in that order, drops a tick that a command superseded and paints once per batch; `StackGame` (`play.cpp`) is the game |
| `Options` | `options.cpp` | the startup switches |

`stackpp.cpp` asks the terminal driver what the terminal is (`rsx::Terminal::probe`) and builds the right
`Display`.  Build with GCC (`rsxcc.py`, see `rsx11m-tools/doc/gcc-rsx11m.md`); it needs the C++ run-time in `GCC.OLB`.
Each polymorphic class has a key function in its `.cpp`: the object format has no COMDAT.
X11 is optional at compile time: `-DSTACKPP_NO_X11` leaves out the window session, `/X11` and every X11 library; the `stackvt` target of the build model is
that task (`STACKVT`, about 19 KB smaller than `STACKPP`, no X11RES dependency).
The task is built with C++ exceptions (the default of a C++ target in the build model: `-fexceptions -fno-rtti`, the throwing `new`, `RSXEH.OLB`); the sources do not
need them, and `"gcc": {"exceptions": false}` on the target would build it without.

## Switches

`STACKPP` or `STACKPP /VT`: the default.  Any ANSI terminal (a DEC VT100 or later) gets `Vt100Display`.
`/REGIS`: ReGIS graphics; refused unless the terminal has ReGIS enabled (`SET /REGIS=TI:` or a VT125, VT240, VT330, VT340).
`/X11`: an X11 window (the display comes from the DISPLAY logical, as for the other X11 clients).
A switch may be shortened to its first letter.  Two different switches are an error.

## Overlays

Each backend has a factory (`makeVt100Display`, `makeRegisDisplay`, `makeX11Display`) in its own module, so the task
builder can put a backend in an overlay segment; the autoload vector of the factory brings it in and the vtable
reaches its methods afterwards.  Only one backend is alive at a time because the segments share memory.
`tests/gcc/build.sh` in [rsx11m-tools](https://github.com/jbrezak/rsx11m-tools) builds the one `STACKPP.TSK` (split I/D, no overlays) with all three backends.

## X11 status

`STACKPP /X11` plays Stacklight in an X11 window on the display named by the DECW$DISPLAY logical (set it with
`SET DISPLAY` in X11CTL, as for the other X11 clients).  There is one task: a `Session` (termsession.cpp or x11session.cpp)
owns the input, the display and the seed, and `play.cpp` is the same for every backend.  The task is linked with the X11
supervisor library (RESSUP=X11RES), so X11RES must be installed even for the terminal backends.  Arrows, SPACE, P/R and Q work as on the terminals; closing the window
quits.  Nothing may print while the window is open: stdio and the X11 transport both use LUN 1.
Tested against an XQuartz display.
