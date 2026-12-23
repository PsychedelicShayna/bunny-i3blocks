#include <errno.h>
#include <locale.h>
#include <math.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/poll.h>
#include <unistd.h>
#include <wchar.h>

#define JSON_MACROS
#include "common.h"

#include "color/color.h"
#include "i3bar.h"
#include "pango.h"
#include "private.h"

int get_volume(int* out, bool* muted)
{
    // Volume: 0.64 [MUTED]

    double vol = 0;

    FILE* fd = popen("wpctl get-volume @DEFAULT_AUDIO_SINK@", "r");

    if(fd == NULL) {
        return -1;
    }

    char mute_char = '\0';
    int  n         = fscanf(fd, "Volume: %lf [MUTE%c]", &vol, &mute_char);

    pclose(fd);

    if(out != NULL) {
        *out = (int)round(vol * 100);
    }

    if(muted != NULL) {
        *muted = mute_char != '\0';
    }

    return n;
}

/*
 * If offset is 0 then volume is set directly to `vol`, otherwise if it is
 * positive e.g. `1` then the volume is increased relative to `vol` and if
 * offset is negative e.g. `-1` the volume is decreased relative to `vol`
 * */
int set_volume(int vol, int offset)
{
    char buf[256];
    memset(buf, 0, 256);

    const char* suffix = "%";

    if(offset == 0) {
        suffix = "%";
    } else if(offset < 0) {
        suffix = "%-";
    } else if(offset > 0) {
        suffix = "%+";
    }

    sprintf(buf, "wpctl set-volume @DEFAULT_AUDIO_SINK@ %d%s", vol, suffix);
    return system(buf);
}

int set_mute(bool mute)
{
    char buf[256];
    memset(buf, 0, 256);

    sprintf(buf, "wpctl set-mute @DEFAULT_AUDIO_SINK@ %d", mute ? 1 : 0);
    return system(buf);
}

int toggle_mute(void)
{
    return system("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle");
}

wchar_t get_volume_icon(void)
{
    //  󰕿 󰕾         󰸈  󰝟  󰝞  󰝝  󰖀 󰕿 󰖁
    // 󰕾 󱄠

    wchar_t normal = L'';
    wchar_t low    = L'';
    wchar_t muted  = L'';

    int  volume   = -1;
    bool is_muted = false;

    get_volume(&volume, &is_muted);

    if(volume == -1) {
        return L'?';
    }

    if(is_muted) {
        return muted;
    }

    if(volume < 50) {
        return low;
    } else {
        return normal;
    }
}

int paint_slider(wchar_t* dst, size_t width, int volume)
{
    // examples
    // ⠶⣿⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶ ⣀⣀⣀⣀⣀⣀⣿⣀⣀ ⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⠤⡇ ⠤⠤⠤⠤⠤⠤⣿⠤⠤

    wchar_t slider[width];
    // wchar_t notch = L'⣿';
    // wchar_t slide = L'⠶';
    wchar_t notch = L'⣿';
    wchar_t slide = L'⠤';

    wmemset(slider, slide, width);

    double idxf = ceil(((double)volume * (double)width) / 100.0);
    int    idx  = (int)fmin(fmax(idxf, 0), (double)width - 1); // clamp

    slider[idx] = notch;
    wmemcpy(dst, slider, width);

    return idx;
}

int map_relative_index(
  int* index, int* perc, int rel_x, size_t size, size_t width, int buckets)
{

    double pcent = ((double)(rel_x * buckets) / (double)width) / 10.0;
    double idx   = (pcent * (double)size) / 100.0;
    double idxc  = fmin(fmax(idx, 0), (double)size);

    if(index != NULL) {
        *index = (int)round(idxc);
    }

    if(perc != NULL) {
        *perc = (int)round(fmin(fmax(pcent, 0), 100));
    }

    return (int)round(idxc);
}

void output(void)
{
    setlocale(LC_ALL, "");

    i3bar_block_t block;
    i3bar_block_init(&block);

    block.markup    = "pango";
    block.full_text = calloc(PANGO_SZMAX, sizeof(wchar_t));
    block.separator = false;

    panspan span;
    panspan_init(&span);

    setvbuf(stdout, NULL, _IONBF, 0); // unbuffered stdout

    char*   line    = NULL;
    size_t  linecap = 0;
    ssize_t linelen;

    bool expanded  = false;
    bool was_muted = false;
    int  prev_vol  = -1;

    bool volume_clamp = false;

    // struct pollfd fds[2] = {
    //     {
    //      .fd     = STDIN_FILENO,
    //      .events = POLLIN,
    //      },
    //     {
    //      .fd     = -1,                      // Placeholder for future events (e.g., signals)
    //       .events = 0,
    //      },
    // };

    struct pollfd pfd = (struct pollfd) {
        .fd     = STDIN_FILENO,
        .events = POLLIN,
    };

    for(int rv = poll(&pfd, 1, 100); rv >= 0;
        rv     = poll(&pfd, 1, expanded ? 2000 : 4000)) {
        // The 2ms here is how long it takes before it collapses back.

        if(rv < 0) {
            if(errno == EINTR) {
                continue;
            }

            perror("poll");
            break;
        } else if(rv == 0) { // Timeout, collapse to icon.
            expanded = false;

            int  vol   = -1;
            bool muted = false;
            get_volume(&vol, &muted);

            if(volume_clamp && vol != prev_vol && vol > 100) {
                int delta = vol - 100;
                set_volume(delta * (vol > 130 ? 2 : 1), -1);
                get_volume(&vol, &muted);
            }

            if(!was_muted && muted) {
                if(vol > 100) {
                    set_volume(45, 0);
                    get_volume(&vol, &muted);
                }
            }

            was_muted = muted;
            prev_vol  = vol;

            char* fg = muted ? FG_DIM_HX : (vol > 100 ? RED_HX : AQUA_HX);

            i3bcat(&block,
                   wpomf(modspan(span, .foreground = fg),
                         PAT_NULL,
                         "%lc",
                         get_volume_icon()));

            i3bar_block_output(&block);
            memset(block.full_text, 0, PANGO_SZMAX * sizeof(wchar_t));

            usleep(1000000);
            continue;
        }

        // if(!FD_ISSET(STDIN_FILENO, &rfds)) {
        //     continue;
        // }

        linelen = getline(&line, &linecap, stdin);
        //
        // if(linelen < 0) {
        //     if(feof(stdin)) { // pipe closed
        //         break;
        //     } else {
        //         perror("getline");
        //         break;
        //     }
        // }

        trim_nl(line);

        i3bar_click_t click = unmarshal_click_json(line);

        int clper = -1;
        int clidx = -1;

        switch(click.button) {
            case I3B_WHEELDOWN:
                set_volume(5, -1);
                break;
            case I3B_WHEELUP:
                set_volume(5, 1);
                break;
            case I3B_RCLICK:
                toggle_mute();

                if(!expanded) {
                    continue;
                }

                break;
            case I3B_LCLICK:
                map_relative_index(
                  &clidx,
                  &clper,
                  // ((double)click.relative_x/100.0)*90.0,
                  //
                  // (size_t)round((double)click.relative_x * 0.80),
                  click.relative_x,
                  16,
                  // (click.width / 100) * 70,
                  // (size_t)round((double)click.width * 0.80),
                  (size_t)click.width - 35,
                  1000);

                if(expanded) {
                    set_volume(clper, 0);
                }
                break;
            case I3B_MCLICK:
                volume_clamp ^= true;
                break;
        }

        bool muted = false;
        int  vol   = -1;

        get_volume(&vol, &muted);
        prev_vol = vol;

        wchar_t slider[17];
        paint_slider(slider, 16, vol);
        slider[16] = L'\0';

        char* fg = muted ? FG_DIM_HX : (vol > 100 ? RED_HX : AQUA_HX);

        i3bcat(&block,
               wpomf(modspan(span, .foreground = fg),
                     PAT_NULL,
                     "%ls %3d%%%s",
                     slider,
                     vol,
                     volume_clamp ? "^" : ""));

        i3bar_block_output(&block);
        memset(block.full_text, 0, PANGO_SZMAX * sizeof(wchar_t));
        usleep(1000);

        expanded = true;
    }

    i3bar_block_cleanup(&block);

    // free(block.full_text);
}

int main(void)
{
    setlocale(LC_ALL, "");
    output();
    return EXIT_SUCCESS;
}
