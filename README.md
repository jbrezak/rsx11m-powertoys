# RSX-11M Power Toys

A collection of small programs for RSX-11M-Plus. **Stacklight** is a falling-block game that draws with DEC ReGIS terminal graphics; **stackpp** is the same game in C++ with its display and keyboard as classes (ReGIS, ANSI or an X11 window); **stackrs** is the same game ported to Rust, drawing with VT100 escape sequences. They run as unprivileged tasks and use the terminal driver for keyboard input and the RSX clock for gravity.

## Build and run Stacklight

The target build uses DEC PDP-11 C, MACRO-11, Task Builder, and MKE. Generate the makefiles and the per-directory source layout with `mkegen.py` from [rsx11m-tools](https://github.com/jbrezak/rsx11m-tools). See the [build guide](doc/stacklight-build.md) for the generation command, host tests, and RSX probes.

### Building natively from the release disk image

The release `powtoy.dsk.gz` (GitHub Releases page) is an ODS-1 disk image, label `POWTOY`, with the sources of Stacklight and the two probes (`CPROBE`, `TTPRB`) and their makefiles `stack.mke` and `cprobe.mke`. Only these targets build natively; `stackpp` and `stackrs` are cross-built.

1. Unpack the image (`gunzip powtoy.dsk.gz`) and transfer `powtoy.dsk` to the RSX-11M-PLUS system with FTP in **binary** type and **block** mode (`bin`, then `quote block`) to preserve the Files-11 file attributes.
2. Connect, mount and build in one login session. `VCP CONN` lasts only as long as the session.

   ```text
   VCP CONN POWTOY.DSK        ! prints the unit, for example VF0:
   ALLOCATE VF0:
   MOUNT VF0:POWTOY
   SET DEFAULT VF0:[POWTOY]
   MKE/MAKEFILE:STACK.MKE/SUMMARY     ! STACK.TSK
   MKE/MAKEFILE:CPROBE.MKE/SUMMARY    ! CPROBE.TSK and TTPRB.TSK
   ```
3. Copy the tasks you want, then release the disk:

   ```text
   SET DEFAULT SY:
   DISMOUNT VF0:
   DEALLOCATE VF0:
   VCP DISCONNECT VF0:
   ```

The release image is built without assembler listings (`mkegen.py --no-listing`), and the compiler rules call `CCC`, the DEC PDP-11 C command under MCR.

### Running

After building with MKE, Open an RSXTERM (or any terminal with ReGIS) with ReGIS enabled, log in with an unprivileged account, and run the built task. For example, if it was built in `SY:[POWTOY]`:

```text
RUN SY:[POWTOY]STACK
```

| Key | Action |
| --- | --- |
| Left / Right or A / D | Move |
| Up or W | Rotate clockwise |
| Down or S | Soft drop |
| Space | Hard drop |
| P | Pause or resume |
| R | Restart |
| Ctrl-L | Refresh the display |
| Q or Ctrl-C | Quit |

## Build and run stackpp

`src/stackpp/` is Stacklight in C++. The game rules (`game.c`), the key decoder (`keys.c`) and the ReGIS writer (`regis.c`) are the unchanged C files of `src/tetris/`; what changes is that the display and the keyboard are classes, so one game runs on three backends and the choice is made at start-up from the terminal driver:

| Switch | Backend | Needs |
|---|---|---|
| `STACKPP` or `/VT` | `Vt100Display`: two-character coloured cells | any ANSI terminal (VT100 or later) |
| `/REGIS` | `RegisDisplay`: ReGIS graphics | a terminal with ReGIS enabled (`SET /REGIS=TI:`, VT125, VT240, VT330, VT340) |
| `/X11` | `X11Display`: 16-pixel cells in an X11 window | an X server named by the `DISPLAY` logical (set with X11CTL) |

A switch may be shortened to its first letter. The main loop is an RSXTL `FrameImpl` with a command map (`onStart`, `onCommand`, `onTick`, `onPaint`, ...), `Scene` draws only the difference between the game and the screen, and `play.cpp` is the same for every backend. The image below is the ReGIS backend running in an RSXTERM window, paused:

![STACKPP /REGIS in an RSXTERM window](doc/images/stackpp-regis.png)

```text
RUN STACKPP/REGIS
```

The keys are the table above. The source is built with the GCC cross compiler (`rsxcc.py` of [rsx11m-tools](https://github.com/jbrezak/rsx11m-tools)) and needs the C++ run-time in `GCC.OLB`; the `stackvt` target of the build model is the same task without X11 (about 19 KB smaller, no X11RES dependency). Each backend has a factory in its own module, so the task builder can place it in an overlay segment. See [src/stackpp/README.md](src/stackpp/README.md) for the classes and the overlay layout.

## Build and run stackrs

stackrs is built by the Rustic toolchain, not by MKE: rustc runs on the host, so `bin/xbuild` drives the crate through the Rust node (core subset, the crate's C, then the same macro11/link11 link as any task). From the build root:

```text
bin/xbuild powertoys            # STACKRS.TSK and STACKRSI.TSK (split I/D)
bin/xtree powertoys             # stage the tree; copies the images for the tests
bin/xtest powertoys stackrs.*   # the VT100 tests on the target
```

The images land in `.vscode/rsx11m/targets/local/build/`; `STACKRS.PKG` (the package of both tasks) is built with them and published by the export. The route, the node's behavior and its troubleshooting are in the [Rust toolchain guide](https://github.com/jbrezak/rsx11m-tools/blob/main/doc/rust11-user-guide.md) in rsx11m-tools.

The keys are the table above; the game starts at once and `Q` quits.

## Project layout

- `src/tetris/` holds the game, ReGIS renderer, and RSX terminal adapter.
- `src/stackpp/` holds the C++ version with the VT100, ReGIS and X11 backends.
- `src/stackrs/` holds the Rust port (the crate) and `tests/stackrs/` its host differential.
- `tests/tetris/` holds the portable tests and native compiler and terminal probes.
- `tools/stackrs.rpm` is the package manifest of the two stackrs tasks.
- `doc/` holds the [build guide](doc/stacklight-build.md).
