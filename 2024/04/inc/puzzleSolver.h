#pragma once

#include <cstdint>
#include <string>
#include <vector>

class PuzzleSolver {
  public:
    explicit PuzzleSolver(const std::string& filename);
    unsigned int getResult();

  private:
    bool scanW(unsigned int x, unsigned int y);
    bool scanNW(unsigned int x, unsigned int y);
    bool scanN(unsigned int x, unsigned int y);
    bool scanNE(unsigned int x, unsigned int y);
    bool scanE(unsigned int x, unsigned int y);
    bool scanSE(unsigned int x, unsigned int y);
    bool scanS(unsigned int x, unsigned int y);
    bool scanSW(unsigned int x, unsigned int y);
    bool scanX(unsigned int x, unsigned int y);
    bool scanPlus(unsigned int x, unsigned int y);

    size_t height;
    size_t width;
    unsigned int total;
    std::vector<std::vector<char>> xmasGrid; // NOLINT
};

class XmasSpeller {
  public:
    XmasSpeller() : state(currX) {}
    bool nextCharMatch(char nextChar);

  private:
    using xmas_state_t = enum {
        currX,
        currM,
        currA
    };
    xmas_state_t state;
};

