#pragma once

#include <string>

#include "file_digest.h"
#include "rules.h"

class Pages {
  public:
    explicit Pages(const std::string& input);
    uint16_t getMiddle();
    [[nodiscard]] bool isCorrectlyOrdered(const Rules& rules) const;
    void correctOrdering(const Rules& rules);

  private:
    std::vector<uint16_t> pages;
};

