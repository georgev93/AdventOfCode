#include "file_digest.h"

#include <fstream>
#include <istream>
#include <sstream>
#include <string>
#include <vector>

using namespace std;

Digester::~Digester() {
    this->_lines.clear();
}

uint16_t Digester::numOfLines() const {
    return this->_numOfLines;
}

string Digester::getLine(uint16_t lineNumber) const {
    return this->_lines.at(lineNumber);
}

void Digester::readInStream(istream* inputStream) {
    string currLine;
    while (std::getline(*inputStream, currLine)) {
        this->_lines.push_back(currLine);
        this->_numOfLines++;
    }
}

FileDigester::FileDigester(const string& filename) {
    ifstream myFile(filename);
    this->readInStream(&myFile);
    myFile.close();
}

StringDigester::StringDigester(const string* const stringBlock) {
    istringstream myStringBlock(*stringBlock);
    this->readInStream(&myStringBlock);
}

