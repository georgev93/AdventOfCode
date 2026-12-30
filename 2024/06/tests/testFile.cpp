#include "CppUTest/TestHarness.h"
// #include "fff/fff.h"
#include <string>

#include "file_digest.h"
#include "puzzleSolver.h"

using namespace std;

const string testCase1 = // NOLINT
    R"(....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...)";

// clang-format off

TEST_GROUP(Basic_g) {
    StringDigester* testDigest;
    void setup() override {
        testDigest = new StringDigester(&testCase1);
    }
    void teardown() override {
        delete testDigest;
    }
};

// clang-format on

TEST(Basic_g, simple) {
    PuzzleSolver mySolver(*testDigest);
    CHECK_EQUAL(41, mySolver.getResult());
}

TEST(Basic_g, part2) {
    PuzzleSolver mySolver(*testDigest);
    CHECK_EQUAL(6, mySolver.getPart2Result());
}

