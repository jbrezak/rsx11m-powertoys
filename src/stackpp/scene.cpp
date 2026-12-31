#include "display.hpp"

Sink::~Sink() {}
Display::~Display() {}
Canvas::~Canvas() {}

namespace { const int colors[] = {0, 1, 2, 3, 4, 5, 6, 8}; }

void Scene::invalidate() { valid_ = false; }

bool Scene::draw(const struct game &g)
{
    unsigned char field[FIELD_H][FIELD_W];
    gmview(&g, field);
    int status = g.over ? Display::Over : g.paused ? Display::Paused : Display::Running;

    bool same = valid_ && g.lines == lines_ && g.score == score_ && g.next == next_ && status == status_;
    if (same)
        for (int y = 0; same && y < FIELD_H; ++y)
            for (int x = 0; x < FIELD_W; ++x)
                if (field[y][x] != field_[y][x]) { same = false; break; }
    if (same)
        return true;

    d_.begin(!valid_);
    if (!valid_)
        d_.frame();
    for (int y = 0; y < FIELD_H; ++y)
        for (int x = 0; x < FIELD_W; ++x) {
            int c = field[y][x];
            if (valid_ ? c != field_[y][x] : c != 0)
                d_.cell(x, y, colors[c]);
        }
    if (!valid_ || g.next != next_) {
        d_.clearNext();
        for (int y = 0; y < 4; ++y)
            for (int x = 0; x < 4; ++x)
                if (gmshap(g.next, 0, x, y))
                    d_.nextCell(x, y, colors[g.next + 1]);
    }
    if (!valid_ || g.score != score_)
        d_.value(Display::Score, g.score);
    if (!valid_ || g.lines != lines_) {
        d_.value(Display::Level, gmlvl(&g));
        d_.value(Display::Rows, g.lines);
    }
    if (!valid_ || status != status_)
        d_.status((Display::Status)status);
    d_.end();
    if (d_.failed()) { valid_ = false; return false; }

    for (int y = 0; y < FIELD_H; ++y)
        for (int x = 0; x < FIELD_W; ++x)
            field_[y][x] = field[y][x];
    score_ = g.score; lines_ = g.lines; next_ = g.next; status_ = status; valid_ = true;
    return true;
}
