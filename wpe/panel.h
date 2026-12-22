#ifndef KOSURF_PANEL_H
#define KOSURF_PANEL_H

#include <stddef.h>
#include <stdint.h>

typedef struct {
  int32_t x, y, w, h;
} PanelDamage;

typedef struct {
  int32_t slot, down, was_down, raw_x, raw_y;
} PanelTouchState;

typedef struct {
  int32_t min_x, min_y, width, height, swap_xy, mirror_x, mirror_y;
} PanelTouchCalibration;

typedef struct {
  int32_t x, y;
} PanelPoint;

enum {
  PANEL_TOUCH_DOWN = 1,
  PANEL_TOUCH_MOVE,
  PANEL_TOUCH_UP,
};

enum {
  PANEL_PAGE_UP = -1,
  PANEL_PAGE_DOWN = 1,
  PANEL_KEY_PRESS,
  PANEL_SENSOR = 4,
};

int32_t kosurf_panel_present(const uint32_t *, uint32_t *, size_t, int32_t, int32_t,
                             int32_t, PanelDamage, PanelDamage *);
int32_t kosurf_panel_touch(PanelTouchState *, const PanelTouchCalibration *,
                           uint16_t, uint16_t, int32_t, int32_t, int32_t,
                           int32_t, int32_t, PanelPoint *);
int32_t kosurf_panel_button(uint16_t, uint16_t, int32_t, int32_t);

#endif
