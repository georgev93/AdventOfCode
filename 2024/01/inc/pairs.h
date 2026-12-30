#pragma once

#include <cstdint>
#include <vector>

using Pair = union {
    struct {
        uint32_t left;
        uint32_t right;
    };
    uint32_t column[2];
};

class PairList {
    using columnt_t = enum {
        left,
        right
    };

  public:
    // PairList();
    uint64_t getTotal();
    uint64_t getSimilarityScore();
    void addPairToList(const Pair* input);
    void sort();

  private:
    std::vector<Pair> pairs;
};
