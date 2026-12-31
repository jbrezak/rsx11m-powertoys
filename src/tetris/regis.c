#include "regis.h"

static int flush(struct regis *r)
{
    if (!r->failed && r->used && r->write(r->context, r->bytes, r->used))
        r->failed = 1;
    r->used = 0;
    return r->failed ? -1 : 0;
}

static void put(struct regis *r, char byte)
{
    if (r->used == sizeof(r->bytes))
        flush(r);
    if (!r->failed)
        r->bytes[r->used++] = byte;
}

static void string(struct regis *r, const char *s)
{
    while (*s)
        put(r, *s++);
}

static void number(struct regis *r, unsigned n)
{
    char digits[3 * sizeof(unsigned)];
    unsigned count = 0;

    do {
        digits[count++] = (char)('0' + n % 10);
        n /= 10;
    } while (n);
    while (count)
        put(r, digits[--count]);
}

static void point(struct regis *r, unsigned x, unsigned y)
{
    put(r, '[');
    number(r, x);
    put(r, ',');
    number(r, y);
    put(r, ']');
}

void rginit(struct regis *r, rg_sink write, void *context)
{
    r->write = write;
    r->context = context;
    r->used = 0;
    r->failed = 0;
    r->color = -1;
}

int rgbeg(struct regis *r, int reset)
{
    if (reset) {
        r->failed = 0;
        r->used = 0;
        string(r, "\033\\");
    }
    r->color = -1;
    string(r, "\033P1pW(R)");
    if (reset)
        string(r, "S(E)");
    return r->failed ? -1 : 0;
}

int rgend(struct regis *r)
{
    string(r, "\033\\");
    return flush(r);
}

void rgpal(struct regis *r)
{
    string(r, "S(M0(L0)1(AH190L56S75)2(AH270L56S70)"
              "3(AH142L62S80)4(AH173L71S78)5(AH234L62S63)"
              "6(AH65L64S70)8(AH105L59S77)7(L92)9(L30))S(I0)S(E)");
}

static void ink(struct regis *r, unsigned color)
{
    if (r->color == (int)color)
        return;
    string(r, "W(I");
    number(r, color);
    put(r, ')');
    r->color = (int)color;
}

void rgfill(struct regis *r, unsigned x, unsigned y,
             unsigned width, unsigned height, unsigned color)
{
    ink(r, color);
    put(r, 'P');
    point(r, x, y);
    string(r, "F(V[+");
    number(r, width - 1);
    string(r, "][,+");
    number(r, height - 1);
    string(r, "][-");
    number(r, width - 1);
    string(r, "][,-");
    number(r, height - 1);
    string(r, "])");
}

void rgtxt(struct regis *r, unsigned x, unsigned y, const char *s)
{
    unsigned char ch;

    ink(r, 7);
    put(r, 'P');
    point(r, x, y);
    string(r, "T'");
    while (*s) {
        ch = (unsigned char)*s++;
        if (ch < 32 || ch > 126)
            ch = '?';
        if (ch == '\'')
            put(r, '\'');
        put(r, (char)ch);
    }
    put(r, '\'');
}
