#pragma once

#include <cstdint>
#include <map>
#include <string>

class Rules {
  public:
    using rulePair_t = std::pair<uint16_t, uint16_t>;

    bool addRuleString(const std::string& inputString);
    static rulePair_t parseRuleStrig(const std::string& inputString);
    [[nodiscard]] bool isValidOrdering(uint16_t first, uint16_t last) const;

  private:
    std::multimap<uint16_t, uint16_t> map;
};
