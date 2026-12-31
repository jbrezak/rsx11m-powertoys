// The Stacklight frame shared by every backend of the one task (STACKPP: /VT, /REGIS, /X11): the game rules (game.c) and the scene that paints
// them, behind the handlers rsx::run calls (rsx/app.h).
#include "play.hpp"
#include <rsx/app.h>
#include "display.hpp"

namespace {

// One game for the task: kept out of the stack (the task runs on a small one).
struct game theGame;

class StackGame : public rsx::FrameImpl<StackGame> {
public:
    explicit StackGame(Display &display) : scene_(display) {}

    bool onStart(rsx::Clock &clock) { return scene_.draw(theGame) && clock.after(gmper(&theGame)); }

    rsx::Outcome onRedraw()
    {
        scene_.invalidate();
        return rsx::Changed;
    }

    rsx::Outcome onQuit(rsx::Clock &) { return rsx::Quit; }

    // Pause and restart stop the clock, change the game, and start the clock again if the game runs.
    rsx::Outcome onPauseOrRestart(rsx::Command id, rsx::Clock &clock)
    {
        if (!clock.cancel()) return rsx::Failed;
        gmact(&theGame, (enum action)id);
        if (!theGame.paused && !theGame.over && !clock.after(gmper(&theGame))) return rsx::Failed;
        return rsx::Changed;
    }

    // Every other command is a move; a move that ends the game stops the clock.
    rsx::Outcome onMove(rsx::Command id, rsx::Clock &clock)
    {
        bool wasRunning = !theGame.paused && !theGame.over;
        gmact(&theGame, (enum action)id);
        if (wasRunning && theGame.over && !clock.cancel()) return rsx::Failed;
        return rsx::Changed;
    }

    RSX_BEGIN_COMMAND_MAP()
        RSX_COMMAND_HANDLER(ACT_QUIT, onQuit)
        RSX_COMMAND_HANDLER_ID(ACT_PAUSE, onPauseOrRestart)
        RSX_COMMAND_HANDLER_ID(ACT_RESTART, onPauseOrRestart)
        RSX_COMMAND_DEFAULT(onMove)
    RSX_END_COMMAND_MAP()

    rsx::Outcome onTick(rsx::Clock &clock)
    {
        if (!clock.cancel()) return rsx::Failed;
        gmact(&theGame, ACT_TICK);
        if (!theGame.paused && !theGame.over && !clock.after(gmper(&theGame))) return rsx::Failed;
        return rsx::Changed;
    }

    bool onPaint() { return scene_.draw(theGame); }

private:
    Scene scene_;
};

}   // namespace

rsx::Status playGame(rsx::EventSource &source, Display &display, unsigned long seed)
{
    gmstrt(&theGame, seed);
    StackGame game(display);
    return rsx::run(source, game);
}
