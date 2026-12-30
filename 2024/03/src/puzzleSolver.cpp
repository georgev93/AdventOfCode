#include "puzzleSolver.h"
#include "file_digest.h"

using namespace std;

PuzzleSolver::PuzzleSolver(const string& filename) {
    FileDigester myFile(filename);
    for (int i = 0; i < myFile.numOfLines(); i++) {
        // this->reportRows.emplace_back(myFile.getLine(i));
    }
}

unsigned int PuzzleSolver::getResult() {
    return 0;
}
