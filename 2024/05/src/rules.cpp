#include "rules.h"
#include <cstdint>
#include <string>
#include <utility>

using namespace std;

bool Rules::addRuleString(const string& inputString) {
    if (inputString.size() == 5) {
        this->map.insert(parseRuleStrig(inputString));
        return true;
    }
    return false;
}

Rules::rulePair_t Rules::parseRuleStrig(const string& inputString) {
    uint16_t leftNum = static_cast<uint16_t>(stoul(inputString.substr(0, 2)));
    uint16_t rightNum = static_cast<uint16_t>(stoul(inputString.substr(3, 2)));

    return make_pair(leftNum, rightNum);
}

bool Rules::isValidOrdering(uint16_t first, uint16_t last) const {
    auto range = this->map.equal_range(last);
    for (auto it = range.first; it != range.second; ++it) {
        if (it->second == first) {
            return false;
        }
    }
    return true;
}

