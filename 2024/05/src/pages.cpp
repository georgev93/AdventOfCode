#include "pages.h"
#include <cstdint>

using namespace std;

Pages::Pages(const string& input) {
    size_t numOfPages = (input.size() + 1) / 3;
    for (size_t i = 0; i < numOfPages; i++) {
        this->pages.push_back(
            static_cast<uint16_t>(stoul(input.substr(i * 3, 2))));
    }
}

uint16_t Pages::getMiddle() {
    size_t middlePageIndex = (this->pages.size() + 1) / 2;
    return this->pages.at(middlePageIndex - 1);
}

bool Pages::isCorrectlyOrdered(const Rules& rules) const {
    for (size_t i = 0; i < this->pages.size() - 1; i++) {
        for (size_t j = i + 1; j < this->pages.size(); j++) {
            if (!rules.isValidOrdering(this->pages.at(i), this->pages.at(j))) {
                return false;
            }
        }
    }
    return true;
}

void Pages::correctOrdering(const Rules& rules) {
    for (size_t i = 0; i < this->pages.size() - 1; i++) {
        for (size_t j = i + 1; j < this->pages.size(); j++) {
            if (!rules.isValidOrdering(this->pages.at(i), this->pages.at(j))) {
                std::swap(this->pages.at(i), this->pages.at(j));
            }
        }
    }
}

