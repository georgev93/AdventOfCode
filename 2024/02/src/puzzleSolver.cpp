#include "puzzleSolver.h"
#include "file_digest.h"

using namespace std;

PuzzleSolver::PuzzleSolver(const string& filename) {
    FileDigester myFile(filename);
    for (int i = 0; i < myFile.numOfLines(); i++) {
        this->reportRows.emplace_back(myFile.getLine(i));
    }
}

uint16_t PuzzleSolver::getTotalSafeReportRows() {
    uint16_t safeReportRowTotal = 0;
    for (auto& reportRow : this->reportRows) {
        if (reportRow.isSafe()) {
            safeReportRowTotal++;
        }
    }
    return safeReportRowTotal;
}
