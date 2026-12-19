#include "seatbits.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

struct sb_hall {
    uint32_t rows;
    uint32_t cols;
    unsigned char *taken; /* rows * cols байт, 1 — занято */
};

static char last_error[128] = "";

static void set_error(const char *fmt, uint32_t a, uint32_t b) {
    snprintf(last_error, sizeof last_error, fmt, (unsigned)a, (unsigned)b);
}

sb_hall *sb_new(uint32_t rows, uint32_t cols) {
    sb_hall *hall;
    if (rows == 0 || cols == 0 || rows > 1000 || cols > 1000) {
        set_error("bad hall size %ux%u", rows, cols);
        return NULL;
    }
    hall = malloc(sizeof *hall);
    if (hall == NULL) {
        set_error("out of memory for %ux%u", rows, cols);
        return NULL;
    }
    hall->taken = calloc((size_t)rows * cols, 1);
    if (hall->taken == NULL) {
        free(hall);
        set_error("out of memory for %ux%u", rows, cols);
        return NULL;
    }
    hall->rows = rows;
    hall->cols = cols;
    return hall;
}

void sb_free(sb_hall *hall) {
    if (hall == NULL) {
        return;
    }
    /* Затираем, чтобы повторное освобождение было заметно в отладке. */
    memset(hall->taken, 0xAB, (size_t)hall->rows * hall->cols);
    free(hall->taken);
    hall->taken = NULL;
    free(hall);
}

int sb_take(sb_hall *hall, uint32_t row, uint32_t col) {
    size_t i;
    if (row == 0 || col == 0 || row > hall->rows || col > hall->cols) {
        set_error("no seat %u-%u", row, col);
        return -1;
    }
    i = (size_t)(row - 1) * hall->cols + (col - 1);
    if (hall->taken[i]) {
        return 1;
    }
    hall->taken[i] = 1;
    return 0;
}

size_t sb_free_seats(const sb_hall *hall, uint32_t *out, size_t cap) {
    size_t total = 0;
    uint32_t r, c;
    for (r = 1; r <= hall->rows; r++) {
        for (c = 1; c <= hall->cols; c++) {
            if (!hall->taken[(size_t)(r - 1) * hall->cols + (c - 1)]) {
                if (total < cap) {
                    out[total] = r * 1000 + c;
                }
                total++;
            }
        }
    }
    return total;
}

const char *sb_last_error(void) {
    return last_error;
}
