#include "file_digest.h"
#include "pairs.h"

#include <cstdio>
#include <fstream>
#include <string>
#include <vector>

#define NUM_DIGITS 5
#define NUM_SPACES 3

using namespace std;

FileDigester::FileDigester(const string& filename) {
    ifstream inputFile(filename);
    string line;

    while (getline(inputFile, line)) {
        this->lines.push_back(line);
    }

    inputFile.close();
}

PairList* FileDigester::getPairs() {
    auto* retVal = new PairList;
    for (int i = 0; i < this->lines.size(); i++) {
        Pair currPair = lineToPair(lines.at(i));
        retVal->addPairToList(&currPair);
    }
    return retVal;
}

Pair FileDigester::lineToPair(const std::string& line) {
    string numOneStr = line.substr(0, NUM_DIGITS);
    string numTwoStr = line.substr(NUM_DIGITS + NUM_SPACES, NUM_DIGITS);
    auto numOne = static_cast<uint32_t>(stoul(numOneStr));
    auto numTwo = static_cast<uint32_t>(stoul(numTwoStr));
    Pair retVal = {{numOne, numTwo}};
    return retVal;
}

