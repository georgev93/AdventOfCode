#include "file_digest.h"

#include <fstream>
#include <string>
#include <vector>

using namespace std;

FileDigester::FileDigester(const string& filename) {
    ifstream inputFile(filename);
    string line;

    while (getline(inputFile, line)) {
        this->lines.push_back(line);
    }

    inputFile.close();
}

uint32_t FileDigester::numOfLines() {
    return this->lines.size();
}

string FileDigester::getLine(uint32_t lineNumber) {
    return this->lines.at(lineNumber);
}

