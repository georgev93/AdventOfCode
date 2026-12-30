#pragma once

#include "file_digest.h"

#include <cstdint>
#include <random>
#include <string>
#include <vector>

class PuzzleSolver {
  public:
    explicit PuzzleSolver(const Digester& digest);
    ~PuzzleSolver();
    unsigned int getResult();
    unsigned int getPart2Result();
    bool traverse();

    const Digester* originalDigester;
    using spotState_t = enum : uint8_t {
        obstical,
        untouched,
        touched
    };

  private:
    using direction_t = enum {
        north,
        east,
        south,
        west
    };
    using spotStateWithDirection_t = struct {
        spotState_t state : 2;
        bool passedNorth : 1;
        bool passedEast : 1;
        bool passedSouth : 1;
        bool passedWest : 1;
        uint8_t : 2;
    };
    using grid_row_t = spotStateWithDirection_t*;
    using grid_t = grid_row_t*;
    using comparison_dimension_t = enum {
        horizontal,
        vertical
    };
    using coord_t = union {
        struct {
            uint16_t row;
            uint16_t col;
        };
        uint16_t arr[2];
    };
    using obstical_coord_t = struct {
        uint16_t row;
        uint16_t col;
        direction_t dir;
    };

    void move();
    void turn();
    bool hasEscaped();

    grid_t grid;
    uint16_t gridWidth;
    uint16_t gridHeight;
    direction_t currDirection;
    uint16_t tilesTouched;
    uint16_t playerRow;
    uint16_t playerCol;
    std::vector<obstical_coord_t> lastObjs;
    coord_t startCoord;
    bool impossible;
};

std::vector<uint16_t> range(uint16_t start, uint16_t end);

