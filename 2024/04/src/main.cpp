#include <iostream>
#include <string>

#include "puzzleSolver.h"

int main(int argc, char* argv[]) { // NOLINT
    PuzzleSolver myPuzzleSolver(argv[1]);

    std::cout << "Final Result: " << std::to_string(myPuzzleSolver.getResult())
              << std::endl;

    return 0;
}

