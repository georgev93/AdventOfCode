#include "puzzleSolver.h"
#include "file_digest.h"
#include "rules.h"

using namespace std;

PuzzleSolver::PuzzleSolver(const Digester& digest) {
    uint16_t currLineIndex = 0;
    while (puzzleRules.addRuleString(digest.getLine(currLineIndex++))) {
    }
    for (uint16_t i = currLineIndex; i < digest.numOfLines(); i++) {
        this->setsOfPages.push_back(Pages(digest.getLine(i)));
    }
}

unsigned int PuzzleSolver::getResult() {
    uint16_t total = 0;
    for (auto pages : this->setsOfPages) {
        if (pages.isCorrectlyOrdered(this->puzzleRules)) {
            // total += pages.getMiddle();
        } else {
            pages.correctOrdering(this->puzzleRules);
            total += pages.getMiddle();
        }
    }
    return total;
}
