#include "puzzleSolver.h"
#include "file_digest.h"
#include <algorithm>
#include <atomic>
#include <cassert>
#include <cstdlib>
#include <iostream>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

using namespace std;

PuzzleSolver::PuzzleSolver(const Digester& digest)
    : currDirection(north), tilesTouched(1), startCoord{{0, 0}},
      originalDigester(&digest), impossible(false) {
    this->gridWidth = static_cast<uint16_t>(digest.getLine(0).size());
    this->gridHeight = static_cast<uint16_t>(digest.numOfLines()); // NOLINT

    this->grid = static_cast<grid_t>(malloc(gridHeight * sizeof(grid_row_t*)));

    for (uint16_t i = 0; i < digest.numOfLines(); i++) {
        this->grid[i] =
            static_cast<grid_row_t>(malloc(gridWidth * sizeof(spotState_t)));

        string currRow = digest.getLine(i);

        for (uint16_t j = 0; j < static_cast<uint16_t>(gridWidth); j++) {
            this->grid[i][j].passedNorth = false;
            this->grid[i][j].passedEast = false;
            this->grid[i][j].passedSouth = false;
            this->grid[i][j].passedWest = false;
            switch (currRow.at(j)) {
                case '#':
                    grid[i][j].state = obstical;
                    break;
                case '.':
                    grid[i][j].state = untouched;
                    break;
                case '^':
                    grid[i][j].state = touched;
                    playerRow = i;
                    playerCol = j;
                    startCoord.row = i;
                    startCoord.col = j;
                    break;
                default:
                    assert(false);
            }
        }
    }
}

PuzzleSolver::~PuzzleSolver() {
    for (uint16_t i = 0; i < this->gridHeight; i++) {
        free(this->grid[i]);
    }
    free(this->grid);
}

bool PuzzleSolver::traverse() {
    while ((!this->hasEscaped()) && (!this->impossible)) {
        this->move();
    }
    return !this->impossible;
}

unsigned int PuzzleSolver::getResult() {
    if (!this->traverse()) {
        return 0;
    }
    return this->tilesTouched;
}

bool tryPossibility(uint16_t i, uint16_t j, const Digester* digester);
bool tryPossibility(uint16_t i, uint16_t j, const Digester* digester) {
    std::stringstream copyStream{};
    for (uint16_t line = 0; line < digester->numOfLines(); line++) {
        string lineString = digester->getLine(line);
        if (line == i) {
            lineString.at(j) = '#';
        }
        copyStream << lineString << endl;
    }
    string copyString = copyStream.str();
    StringDigester tempDigester(&copyString);
    PuzzleSolver testPuzzle(tempDigester);
    return testPuzzle.traverse();
}

unsigned int PuzzleSolver::getPart2Result() {
    vector<thread> threads;
    atomic<uint16_t> part2Result{0};
    const size_t numThreads = thread::hardware_concurrency();
    this->traverse();
    this->grid[startCoord.row][startCoord.col].state = untouched;
    for (uint16_t i = 0; i < this->gridHeight; i++) {
        for (uint16_t j = 0; j < this->gridWidth; j++) {
            if (this->grid[i][j].state == touched) {
                // cout << "Attempting new puzzle: " << endl << copyString;
                /*if (!tryPossibility(copyString)) {*/
                /*    part2Result++;*/
                /*}*/
                while (threads.size() >= numThreads) {
                    if (threads.front().joinable()) {
                        threads.front().join();
                        threads.erase(threads.begin());
                    }
                }
                const Digester* digester = this->originalDigester;
                threads.emplace_back([i, j, digester, &part2Result]() {
                    if (!tryPossibility(i, j, digester)) {
                        part2Result++;
                    }
                    // cout << part2Result << endl;
                });
            }
        }
    }
    for (auto& thread : threads) {
        if (thread.joinable()) {
            thread.join();
        }
    }
    return part2Result;
}

void PuzzleSolver::move() {
    uint16_t proposedRow = playerRow;
    uint16_t proposedCol = playerCol;

    switch (this->currDirection) {
        case north:
            proposedRow--;
            break;
        case east:
            proposedCol++;
            break;
        case south:
            proposedRow++;
            break;
        case west:
            proposedCol--;
            break;
    }

    switch (this->grid[proposedRow][proposedCol].state) {
        case obstical:
            this->turn();
            break;
        case untouched:
            this->grid[proposedRow][proposedCol].state = touched;
            switch (this->currDirection) {
                case north:
                    this->grid[proposedRow][proposedCol].passedNorth = true;
                    break;
                case east:
                    this->grid[proposedRow][proposedCol].passedEast = true;
                    break;
                case south:
                    this->grid[proposedRow][proposedCol].passedSouth = true;
                    break;
                case west:
                    this->grid[proposedRow][proposedCol].passedWest = true;
                    break;
            }
            this->tilesTouched++;
            this->playerRow = proposedRow;
            this->playerCol = proposedCol;
            break;
        case touched:
            switch (this->currDirection) {
                case north:
                    if (this->grid[proposedRow][proposedCol].passedNorth) {
                        this->impossible = true;
                    }
                    this->grid[proposedRow][proposedCol].passedNorth = true;
                    break;
                case east:
                    if (this->grid[proposedRow][proposedCol].passedEast) {
                        this->impossible = true;
                    }
                    this->grid[proposedRow][proposedCol].passedEast = true;
                    break;
                case south:
                    if (this->grid[proposedRow][proposedCol].passedSouth) {
                        this->impossible = true;
                    }
                    this->grid[proposedRow][proposedCol].passedSouth = true;
                    break;
                case west:
                    if (this->grid[proposedRow][proposedCol].passedWest) {
                        this->impossible = true;
                    }
                    this->grid[proposedRow][proposedCol].passedWest = true;
                    break;
            }
            this->playerRow = proposedRow;
            this->playerCol = proposedCol;
            break;
        default: // NOLINT default
            assert(false);
    }
}

void PuzzleSolver::turn() {
    switch (this->currDirection) {
        case north:
            this->currDirection = east;
            break;
        case east:
            this->currDirection = south;
            break;
        case south:
            this->currDirection = west;
            break;
        case west:
            this->currDirection = north;
            break;
    }
}

bool PuzzleSolver::hasEscaped() {
    switch (this->currDirection) {
        case north:
            return (this->playerRow == 0);
        case east:
            return (this->playerCol == (gridWidth - 1));
        case south:
            return (this->playerRow == (gridHeight - 1));
        case west:
            return (this->playerCol == 0);
    }
}

