#include <iostream>
#include <string>

#include "puzzleSolver.h"

int main(int argc, char* argv[]) { // NOLINT
    PuzzleSolver myPuzzleSolver(argv[1]);

    std::cout << "Total number of safe rows: "
              << myPuzzleSolver.getTotalSafeReportRows() << std::endl;

    return 0;
}

