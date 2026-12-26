#include <stdint.h>
#include "bridge.h"

extern "C" {
struct FrameHeader {
    uint32_t size;
};

int copy_frame(char* dst, const char* src) {
    strcpy(dst, src);
    return 0;
}
}
