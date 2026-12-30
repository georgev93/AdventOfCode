#include <iostream>
#include <string>

#include "file_digest.h"
#include "puzzleSolver.h"

int main(int argc, char* argv[]) { // NOLINT

    FileDigester myFile(argv[1]);
    PuzzleSolver myPuzzleSolver(myFile);

    std::cout << "Final Result: " << std::to_string(myPuzzleSolver.getResult())
              << std::endl;

    return 0;
}

