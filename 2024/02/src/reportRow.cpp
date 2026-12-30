#include "reportRow.h"

#include <iostream>
#include <sstream>
#include <string>
#include <vector>

#define ABS_DIFF(a, b) (a > b) ? (a - b) : (b - a)
#define CURR_DIRECTION(a, b) (a > b) ? (falling) : (rising)

using namespace std;

using change_t = enum {
    rising,
    falling
};

ReportRow::ReportRow(const string& input) : reportString(input) {
    istringstream stringStream(input);

    string currString;

    while (getline(stringStream, currString, ' ')) {
        this->reports.push_back(static_cast<uint16_t>(stoul(currString)));
    }
}

bool ReportRow::isSafe() {
    uint16_t failurePosition = 0;

    if (ReportRow::_isSafe(this->reports, &failurePosition)) {
        return true;
    }

    uint16_t junk = 0;

    std::vector<uint16_t> tempArray = this->reports;
    tempArray.erase(tempArray.begin() + failurePosition);
    if (ReportRow::_isSafe(tempArray, &junk)) {
        return true;
    }

    tempArray = this->reports;
    tempArray.erase(tempArray.begin() + failurePosition - 1);
    if (ReportRow::_isSafe(tempArray, &junk)) {
        return true;
    }

    if (failurePosition < 2) {
        return false;
    }

    tempArray = this->reports;
    tempArray.erase(tempArray.begin() + failurePosition - 2);
    if (ReportRow::_isSafe(tempArray, &junk)) {
        return true;
    }
    return false;
}

bool ReportRow::_isSafe(const vector<uint16_t>& array, uint16_t* posOfFailure) {
    uint16_t lastVal = array.at(0);
    change_t direction = CURR_DIRECTION(array.at(0), array.at(1));

    for (int i = 1; i < array.size(); i++) {
        uint16_t currVal = array.at(i);
        uint16_t absDiff = ABS_DIFF(lastVal, currVal);
        change_t currDir = CURR_DIRECTION(lastVal, currVal);

        if (absDiff > 3) {
            *posOfFailure = i;
            return false;
        }
        if (absDiff == 0) {
            *posOfFailure = i;
            return false;
        }
        if (currDir != direction) {
            *posOfFailure = i;
            return false;
        }
        lastVal = currVal;
    }
    /*cout << "Safe: " << arraytring << endl;*/
    return true;
}
