#pragma once

#include <cstdint>
#include <string>
#include <vector>

class ReportRow {
  public:
    explicit ReportRow(const std::string& input);
    bool isSafe();

  private:
    static bool _isSafe(const std::vector<std::uint16_t>& array,
                        uint16_t* posOfFailure);
    std::vector<std::uint16_t> reports;
    std::string reportString;
};

