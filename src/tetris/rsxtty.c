#include <rsxsys.h>

#include "rsxtty.h"

/* Function and characteristic codes from RSXMAC QIOSY$ and TTSYM$. */
#define IO_ATT 01400
#define IO_DET 02000
#define IO_KIL 00012
#define IO_RAL 01010
#define IO_WAL 00410
#define TF_RNE 00020
#define SF_GMC 02560
#define SF_SMC 02440
#define TC_RGS 0126
#define TC_FDX 52

/* LUN 4 is reserved from the C RTL by prlun.mac. */
static short lun = 4;
#define OMIT (short *)-1
static short input_flag = 1;
static short timer_flag = 2;
static short write_flag = 3;
static short ticks;
static short read_status[2];
static short read_parameters[6];
static unsigned char input_byte;
static int attached, reading, changed_duplex, graphics_started;

static int io_success(short status)
{
    return (status & 0377) == 1;
}

static int terminal_io(short function, short *parameters)
{
    short status, iosb[2] = {0, 0};

    WTQIO(&function, &lun, &write_flag, OMIT, iosb, parameters, &status);
    return status < 0 || !io_success(iosb[0]) ? -1 : 0;
}

static int control(short function)
{
    return terminal_io(function, OMIT);
}

static int characteristics(short function, unsigned char *bytes, short size)
{
    short parameters[6] = {0};

    parameters[0] = (short)(unsigned long)bytes;
    parameters[1] = size;
    return terminal_io(function, parameters);
}

int ttopen(void)
{
    short status, now[8], unit = 0;
    short device = 'T' | ('I' << 8);
    unsigned char mode[4] = {TC_RGS, 0, TC_FDX, 0};

    GETTIM(now, &status);
    if (status < 0 || now[7] <= 0)
        return -1;
    ticks = now[7];

    ASNLUN(&lun, &device, &unit, &status);
    if (status < 0 || control(IO_ATT))
        return -1;
    attached = 1;
    if (characteristics(SF_GMC, mode, sizeof(mode))) {
        ttclos();
        return -1;
    }
    if (!mode[1]) {
        ttclos();
        return -2;
    }
    if (!mode[3]) {
        mode[3] = 1;
        if (characteristics(SF_SMC, mode + 2, 2)) {
            ttclos();
            return -1;
        }
        changed_duplex = 1;
    }
    read_parameters[0] = (short)(unsigned long)&input_byte;
    read_parameters[1] = 1;
    return 0;
}

int ttpost(void)
{
    short function = IO_RAL | TF_RNE;
    short status;

    QIO(&function, &lun, &input_flag, OMIT, read_status, read_parameters,
        &status);
    if (status < 0)
        return -1;
    reading = 1;
    return 0;
}

int ttget(unsigned char *byte)
{
    reading = 0;
    if (!io_success(read_status[0]) || read_status[1] != 1)
        return -1;
    *byte = input_byte;
    return 0;
}

int ttput(void *context, const char *bytes, unsigned count)
{
    short function = IO_WAL;
    short parameters[6] = {0};

    (void)context;
    graphics_started = 1;
    parameters[0] = (short)(unsigned long)bytes;
    parameters[1] = (short)count;
    return terminal_io(function, parameters);
}

int ttarm(int ms)
{
    short duration = (short)((ms * (long)ticks + 999L) / 1000L);
    short units = 1;
    short status;

    MARK(&timer_flag, &duration, &units, &status);
    return status < 0 ? -1 : 0;
}

int ttstop(void)
{
    short status;

    CANMT(&timer_flag, &status);
    if (status < 0)
        return -1;
    CLREF(&timer_flag, &status);
    return status < 0 ? -1 : 0;
}

int ttwait(void)
{
    short status;
    int events = 0;

    WFLORS(&status, &input_flag, &timer_flag);
    if (status < 0)
        return -1;
    READEF(&input_flag, &status);
    if (status < 0)
        return -1;
    if (status == 2)
        events |= TTY_KEY;
    READEF(&timer_flag, &status);
    if (status < 0)
        return -1;
    if (status == 2)
        events |= TTY_TICK;
    return events;
}

void ttclos(void)
{
    short status;
    unsigned char duplex[2] = {TC_FDX, 0};

    if (!attached)
        return;
    ttstop();
    if (reading && control(IO_KIL) == 0)
        WAITFR(&input_flag, &status);
    if (graphics_started)
        ttput(0, "\033\\", 2);
    if (changed_duplex)
        characteristics(SF_SMC, duplex, sizeof(duplex));
    if (control(IO_DET) == 0) {
        attached = 0;
        reading = 0;
    }
}

unsigned long ttseed(void)
{
    short status, now[8];

    GETTIM(now, &status);
    if (status < 0)
        return 1UL;
    return ((((unsigned long)now[3] * 60 + now[4]) * 60 + now[5]) << 12)
           | (unsigned long)now[6];
}
