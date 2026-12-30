#include <iostream>
#include <string>

#include "mul_extractor.h"

int main(int argc, char* argv[]) { // NOLINT
    MulExtractor myPuzzleSolver(argv[1]);

    std::cout << "Final Result: " << std::to_string(myPuzzleSolver.getResult())
              << std::endl;

    return 0;
}

