// The Stacklight run: new game from seed, then commands and ticks until quit (success) or a device failure.
#ifndef STACKPP_PLAY_HPP
#define STACKPP_PLAY_HPP
#include <rsx/app.h>
class Display;
rsx::Status playGame(rsx::EventSource &source, Display &display, unsigned long seed);
#endif
