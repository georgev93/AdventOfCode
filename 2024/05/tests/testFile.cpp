#include "CppUTest/TestHarness.h"
// #include "fff/fff.h"
#include <string>

#include "file_digest.h"
#include "pages.h"
#include "puzzleSolver.h"
#include "rules.h"

using namespace std;

const string testCase1 = // NOLINT
    R"(47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47)";

// clang-format off

TEST_GROUP(Basic_g) {
    const Digester* testDigest;
    void setup() override {
        testDigest = new StringDigester(&testCase1);
    }
    void teardown() override {
        delete testDigest;
    }
};

// clang-format on

TEST(Basic_g, testCaseCheck) {
    CHECK_EQUAL(28, testDigest->numOfLines());
}

TEST(Basic_g, simple) {
    Rules myRules;

    PuzzleSolver myPuzzleSolver(*testDigest);
    CHECK_EQUAL(143, myPuzzleSolver.getResult());
}

