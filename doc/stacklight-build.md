# Stacklight build and test

Stacklight is a ReGIS falling-block game for RSX-11M-Plus. The source is in `src/tetris/` and the host tests in `tests/tetris/`.

## Host checks

From the workspace root, build and run the deterministic tests with Clang.

```sh
clang -std=c89 -pedantic -Wall -Wextra -Werror \
    -fsanitize=address,undefined -Isrc/tetris \
    src/tetris/game.c src/tetris/keys.c src/tetris/regis.c \
    src/tetris/draw.c tests/tetris/portable.c -o /tmp/powtoy-portable
/tmp/powtoy-portable
```

The tests cover representative gameplay and collision cases, fragmented arrow keys, ReGIS framing and batching, and dirty-frame recovery. Run the sibling `macck.py` on `src/tetris/prlun.mac` when changing the LUN reservation module.

## RSX-11M-Plus build

Generate the build files with `mkegen.py` from [rsx11m-tools](https://github.com/jbrezak/rsx11m-tools), which writes the MKE makefiles and the source files for each `remoteRoot` of `rsx11m.build.json` into an output directory (a mounted RSX directory, or a local directory for later transfer).

```sh
python3 mkegen.py --model rsx11m.build.json --outputRoot /path/to/staging
```

The target needs flat Files-11 names: ODS-1 allows up to nine characters for the name and three for the type, using ASCII letters, digits, or `$`; an empty type is valid for `MAKEFILE`. Check the generated names for invalid characters and collisions before transfer. The generated C compile rules call `CC`; in MCR the command is `CCC`, so use `CCC/LIST`. See `RSX11M-Plus/ods11.txt` in the DEC OCR archive, sections 3.4.2.1 and 3.4.2.2.

Place the generated files in a writable RSX build directory. Open an MCR session with an authorized build account and set that directory as the default. The examples use `SY:[POWTOY]`. Build the probe group first on initial qualification, then build the game.

```text
SET DEFAULT SY:[POWTOY]
MKE/MAKEFILE:TESTS.MKE
MKE
```

Inspect the compiler listings and TKB maps, especially the RSX system calls, the EIS run-time library and the LUN 4 reservation symbol. Use an RSXTERM session for the target terminal and gameplay checks and check that `DEV TI:` lists `Regis`. Stacklight and the terminal probe check the driver's ReGIS flag (`TC.RGS`). For acceptance, also exercise RSXTERM with VT220 device attributes and `Regis` enabled. Run the probes and game from an unprivileged RSXTERM session. Verify the session identity before recording unprivileged acceptance.

```text
RUN SY:[POWTOY]CPROBE
RUN SY:[POWTOY]TTPRB
RUN SY:[POWTOY]STACK
```

Record the reported integer widths. The terminal probe draws a filled block and text, then draws four small squares at half-second intervals while a keyboard read is pending. Keep your hands off the keyboard until it prints its pass line. This checks gravity's timer and output path independently of keyboard input. Check the block visually and confirm the command prompt is usable after returning. In the game, use the arrows or A/D/W/S, Space to drop, P to pause, R to restart, Ctrl-L to refresh and Q or Ctrl-C to quit.

## Qualification status

The RSX-11M-Plus target built `CPROBE.TSK` and `TTPRB.TSK` using `MKE/MAKEFILE:TESTS.MKE`. The compiler listings and TKB maps showed no diagnostics. The reported target runs were:

```text
CPROBE: char=8 int=16 long=32
TTPRB: PASS
```

Target tests passed after Stacklight switched to the `TC.RGS` capability check.

The host suite also passed with address and undefined-behavior sanitizers, and the LUN reservation module assembled with the local MACRO-11 tool.

Full gameplay acceptance, post-change input latency in RSXTERM, and 9600-baud measurements remain pending. Per-user score persistence is a post-MVP item and will use `SYS$LOGIN`.

The DEC [PDP-11 C Run-Time Library Reference Manual](https://archive.computerhistory.org/resources/access/text/2024/03/102748479-05-006-acc.pdf) documents LUN reservation, native libraries and the FORTRAN linkage used by `RSXSYS.H`.

## Cross build with GCC: STACKPP

The `stackpp` target of `rsx11m.build.json` is the C++ task. It is cross-only: it is built with the GCC cross compiler and linked with `link11`, never on the target with MKE (the Rust targets `stackrs` and `stackrsi` are cross-only in the same way). It used to be in a separate `rsx11m.gcc.build.json`; that file is gone.  With the `rsx11m-tools` release on `PATH`:

```sh
rsx11m-build rsx11m.build.json build-gcc build-gcc/STACKPP/STACKPP.TSK   # STACKPP alone
```

STACKPP is linked with the X11 supervisor-mode library (for its `/X11` backend), so it needs the x11 project's `X11.MLB`, `XWLIB.OLB`, `X11LIB.OLB`, `X11RES.STB` and `X11RES.TSK`.  They all come from the x11 project's `X11` package: unpack it with `mkpkg --verify PKG --extract DIR` and give `rsx11m-build` the directory as the logical `X11$LIB`:

```sh
RSX_MKCROSS_ARGS='--map X11$LIB=DIR --map LB=DIR' rsx11m-build rsx11m.build.json build-gcc all
```

`x11c.mac` is the MACRO-11 shim between STACKPP's C++ and X11LIB/XWLIB; it names the macro library as `LB:[X11]X11`.
