#include "puzzleSolver.h"
#include "file_digest.h"
#include <cstddef>

using namespace std;

PuzzleSolver::PuzzleSolver(const string& filename)
    : height(0), width(0), total(0) {
    FileDigester myFile(filename);
    for (unsigned int i = 0; i < myFile.numOfLines(); i++) {
        string currRow = myFile.getLine(i);
        vector<char> rowOut;

        for (char j : currRow) {
            rowOut.push_back(j);
        }
        xmasGrid.push_back(rowOut);
    }
    this->height = xmasGrid.size();
    this->width = xmasGrid.at(0).size();
}

unsigned int PuzzleSolver::getResult() {
    for (unsigned int i = 1; i < (this->width - 1); i++) {
        for (unsigned int j = 1; j < (this->height - 1); j++) {
            if (this->xmasGrid.at(j).at(i) == 'A') {
                if (this->scanX(j, i)) {
                    this->total++;
                }
                /*if (this->scanPlus(j, i)) {*/
                /*    this->total++;*/
                /*}*/
            }
        }
    }
    return this->total;
}

bool PuzzleSolver::scanPlus(unsigned int x, unsigned int y) {
    unsigned int Mcount = 0;
    unsigned int Scount = 0;

    if (this->xmasGrid.at(x).at(y - 1) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x).at(y - 1) == 'S') {
        Scount++;
    }

    if (this->xmasGrid.at(x + 1).at(y) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x + 1).at(y) == 'S') {
        Scount++;
    }

    if (this->xmasGrid.at(x).at(y + 1) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x).at(y + 1) == 'S') {
        Scount++;
    }

    if (this->xmasGrid.at(x - 1).at(y) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x - 1).at(y) == 'S') {
        Scount++;
    }
    if ((Mcount == 2) && (Scount == 2)) {
        if (this->xmasGrid.at(x - 1).at(y - 1) !=
            this->xmasGrid.at(x + 1).at(y + 1))
        {
            return true;
        }
    }

    return false;
}

bool PuzzleSolver::scanX(unsigned int x, unsigned int y) {
    unsigned int Mcount = 0;
    unsigned int Scount = 0;

    if (this->xmasGrid.at(x - 1).at(y - 1) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x - 1).at(y - 1) == 'S') {
        Scount++;
    }

    if (this->xmasGrid.at(x + 1).at(y - 1) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x + 1).at(y - 1) == 'S') {
        Scount++;
    }

    if (this->xmasGrid.at(x - 1).at(y + 1) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x - 1).at(y + 1) == 'S') {
        Scount++;
    }

    if (this->xmasGrid.at(x + 1).at(y + 1) == 'M') {
        Mcount++;
    } else if (this->xmasGrid.at(x + 1).at(y + 1) == 'S') {
        Scount++;
    }

    if ((Mcount == 2) && (Scount == 2)) {
        if (this->xmasGrid.at(x - 1).at(y - 1) !=
            this->xmasGrid.at(x + 1).at(y + 1))
        {
            return true;
        }
    }

    return false;
}

bool PuzzleSolver::scanW(unsigned int x, unsigned int y) {
    if (x < 3) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y).at(x - 1))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y).at(x - 2))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y).at(x - 3))) {
        return false;
    }
    return true;
}

bool PuzzleSolver::scanNW(unsigned int x, unsigned int y) {
    if (x < 3) {
        return false;
    }
    if (y < 3) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 1).at(x - 1))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 2).at(x - 2))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 3).at(x - 3))) {
        return false;
    }
    return true;
}

bool PuzzleSolver::scanN(unsigned int x, unsigned int y) {
    if (y < 3) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 1).at(x))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 2).at(x))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 3).at(x))) {
        return false;
    }
    return true;
}

bool PuzzleSolver::scanNE(unsigned int x, unsigned int y) {
    if ((this->width - x) < 4) {
        return false;
    }
    if (y < 3) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 1).at(x + 1))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 2).at(x + 2))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y - 3).at(x + 3))) {
        return false;
    }
    return true;
}

bool PuzzleSolver::scanE(unsigned int x, unsigned int y) {
    if ((this->width - x) < 4) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y).at(x + 1))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y).at(x + 2))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y).at(x + 3))) {
        return false;
    }
    return true;
}

bool PuzzleSolver::scanSE(unsigned int x, unsigned int y) {
    if ((this->width - x) < 4) {
        return false;
    }
    if ((this->height - y) < 4) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 1).at(x + 1))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 2).at(x + 2))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 3).at(x + 3))) {
        return false;
    }
    return true;
}

bool PuzzleSolver::scanS(unsigned int x, unsigned int y) {
    if ((this->height - y) < 4) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 1).at(x))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 2).at(x))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 3).at(x))) {
        return false;
    }
    return true;
}

bool PuzzleSolver::scanSW(unsigned int x, unsigned int y) {
    if (x < 3) {
        return false;
    }
    if ((this->height - y) < 4) {
        return false;
    }
    XmasSpeller currSpeller;
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 1).at(x - 1))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 2).at(x - 2))) {
        return false;
    }
    if (!currSpeller.nextCharMatch(this->xmasGrid.at(y + 3).at(x - 3))) {
        return false;
    }
    return true;
}

bool XmasSpeller::nextCharMatch(char nextChar) {
    switch (this->state) { // NOLINT
        case currX:
            if (nextChar == 'M') {
                this->state = currM;
                return true;
            }
            return false;
        case currM:
            if (nextChar == 'A') {
                this->state = currA;
                return true;
            }
            return false;
        case currA:
            return (nextChar == 'S');
    }
}

