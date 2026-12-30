#include "mul_extractor.h"
#include "file_digest.h"

#include <cstdio>
#include <fstream>
#include <iostream>
#include <istream>
#include <sstream>
#include <string>

using namespace std;

MulExtractor::MulExtractor(const string& input) {
    FileDigester myFile(input);
    bool enableFlag = true;
    for (unsigned int i = 0; i < myFile.numOfLines(); i++) {
        string currLine = myFile.getLine(i);

        stringstream lineStream(currLine);

        Crawler lineCrawler(&lineStream, &enableFlag);

        vector<multEquation_t> multTableFromLine = lineCrawler.getMultPairs();

        this->multTable.insert(this->multTable.end(),
                               multTableFromLine.begin(),
                               multTableFromLine.end());
    }
}

unsigned int MulExtractor::getResult() {
    unsigned int retVal = 0;
    for (const auto& multEquation : this->multTable) {
        retVal += multEquation.product;
    }
    return retVal;
}

Crawler::Crawler(istream* inputStream, bool* externEnableFlag) // NOLINT
    : enableFlag(externEnableFlag), state(waiting) {
    char currChar = 0;
    while (inputStream->get(currChar)) {
        switch (this->state) { // NOLINT
            case waiting:
                if (currChar == 'm') {
                    this->state = mul_m;
                    clearNumStrings();
                } else if (currChar == 'd') {
                    this->state = en_d;
                }
                break;
            case mul_m:
                if (currChar == 'u') {
                    this->state = mul_u;
                } else {
                    this->state = waiting;
                }
                break;
            case mul_u:
                if (currChar == 'l') {
                    this->state = mul_l;
                } else {
                    this->state = waiting;
                }
                break;
            case mul_l:
                if (currChar == '(') {
                    this->state = mul_leftParen;
                } else {
                    this->state = waiting;
                }
                break;
            case mul_leftParen:
                if ((currChar >= '0') && (currChar <= '9')) {
                    this->state = mul_num;
                    this->leftNum.push_back(currChar);
                } else {
                    this->state = waiting;
                }
                break;
            case mul_num:
                if ((currChar >= '0') && (currChar <= '9')) {
                    this->leftNum.push_back(currChar);
                } else if (currChar == ',') {
                    this->state = mul_comma;
                } else {
                    this->state = waiting;
                }
                break;
            case mul_comma:
                if ((currChar >= '0') && (currChar <= '9')) {
                    this->rightNum.push_back(currChar);
                    this->state = mul_secondNum;
                } else {
                    this->state = waiting;
                }
                break;
            case mul_secondNum:
                if ((currChar >= '0') && (currChar <= '9')) {
                    this->rightNum.push_back(currChar);
                } else if (currChar == ')') {
                    this->loadMultEquationToTable();
                    this->state = waiting;
                } else {
                    this->state = waiting;
                }
                break;
            case en_d:
                if (currChar == 'o') {
                    this->state = en_o;
                } else {
                    this->state = waiting;
                }
                break;
            case en_o:
                if (currChar == 'n') {
                    this->state = en_n;
                } else if (currChar == '(') {
                    this->state = en_leftParen;
                } else {
                    this->state = waiting;
                }
                break;
            case en_n:
                if (currChar == '\'') {
                    this->state = en_apos;
                } else {
                    this->state = waiting;
                }
                break;
            case en_apos:
                if (currChar == 't') {
                    this->state = en_t;
                } else {
                    this->state = waiting;
                }
                break;
            case en_t:
                if (currChar == '(') {
                    this->state = en_n_leftParen;
                } else {
                    this->state = waiting;
                }
                break;
            case en_n_leftParen:
                if (currChar == ')') {
                    *this->enableFlag = false;
                }
                this->state = waiting;
                break;
            case en_leftParen:
                if (currChar == ')') {
                    *this->enableFlag = true;
                }
                this->state = waiting;
                break;
        }
    }
}

vector<multEquation_t> Crawler::getMultPairs() {
    return this->multTable;
}

void Crawler::loadMultEquationToTable() {
    if (!*this->enableFlag) {
        return;
    }

    auto leftInt = static_cast<unsigned int>(stoul(this->leftNum));
    auto rightInt = static_cast<unsigned int>(stoul(this->rightNum));
    multEquation_t retVal = {{leftInt, rightInt, (leftInt * rightInt)}};
    this->multTable.push_back(retVal);
}

void Crawler::clearNumStrings() {
    this->leftNum.clear();
    this->rightNum.clear();
}

