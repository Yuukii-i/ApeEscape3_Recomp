// FEAT-SCN1: Standalone test for rd_scenery_decode
#include "rd_scenery_decode.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <random>
#include <vector>

static int testGarbage() {
    constexpr size_t kSize = 32u * 1024u * 1024u;
    std::vector<uint8_t> buf(kSize, 0);
    RdScenery out;
    if (rdSceneryDecode(buf.data(), buf.size(), out)) {
        std::fprintf(stderr, "garbage fail: zero buffer returned true\n");
        return 1;
    }

    std::mt19937 rng(0x12345678u);
    for (size_t i = 0; i < kSize; i += 4) {
        uint32_t v = rng();
        std::memcpy(buf.data() + i, &v, 4);
    }
    RdScenery out2;
    (void)rdSceneryDecode(buf.data(), buf.size(), out2);
    std::printf("garbage ok\n");
    return 0;
}

int main(int argc, char **argv) {
    if (argc < 2) {
        std::fprintf(stderr, "usage: scenery_test <dump.bin | --garbage>\n");
        return 1;
    }
    if (std::strcmp(argv[1], "--garbage") == 0) {
        return testGarbage();
    }

    std::ifstream f(argv[1], std::ios::binary | std::ios::ate);
    if (!f) {
        std::fprintf(stderr, "failed to open %s\n", argv[1]);
        return 1;
    }
    std::streamsize sz = f.tellg();
    if (sz <= 0) {
        std::fprintf(stderr, "empty file %s\n", argv[1]);
        return 1;
    }
    f.seekg(0, std::ios::beg);
    std::vector<uint8_t> buf(static_cast<size_t>(sz));
    if (!f.read(reinterpret_cast<char *>(buf.data()), sz)) {
        std::fprintf(stderr, "failed to read %s\n", argv[1]);
        return 1;
    }

    RdScenery out;
    rdSceneryDecode(buf.data(), buf.size(), out);
    std::printf("pieces=%zu triangles=%zu shadowModels=%zu actors=%zu excluded=%zu\n",
                out.pieces.size(), out.triangleCount(), out.shadowModels.size(), out.actors.size(), out.excludedCastTriangles); // FEAT-SCN5 FEAT-SCN8 FIX-SCN19
    return 0;
}
