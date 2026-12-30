#include "pairs.h"

#include <algorithm> // sort
#include <iostream>
#include <vector>

using namespace std;

uint64_t PairList::getTotal() {
    uint64_t total = 0;
    for (auto& pair : this->pairs) {
        if (pair.left > pair.right) {
            total += pair.left - pair.right;
        } else {
            total += pair.right - pair.left;
        }
    }
    return total;
}

uint64_t PairList::getSimilarityScore() {
    uint32_t matches = 0;
    uint64_t total = 0;
    for (auto& pair : this->pairs) {
        uint32_t leftVal = pair.left;
        matches = 0;
        for (auto& pair_ : this->pairs) {
            if (leftVal == pair_.right) {
                matches++;
            }
        }
        total += static_cast<uint64_t>(matches * leftVal);
    }
    return total;
}

void PairList::addPairToList(const Pair* const input) {
    this->pairs.push_back(*input);
}

void PairList::sort() {
    for (int col = 0; col < 2; col++) {
        vector<uint32_t> sortSpace;
        for (auto& pair : this->pairs) {
            sortSpace.push_back(pair.column[col]);
        }
        std::sort(sortSpace.begin(), sortSpace.end());
        for (int i = 0; i < this->pairs.size(); i++) {
            this->pairs.at(i).column[col] = sortSpace.at(i);
        }
        sortSpace.clear();
    }
}

