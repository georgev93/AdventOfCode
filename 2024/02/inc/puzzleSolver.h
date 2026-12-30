#pragma once

#include "reportRow.h"

#include <cstdint>
#include <string>
#include <vector>

class PuzzleSolver {
  public:
    explicit PuzzleSolver(const std::string& filename);
    uint16_t getTotalSafeReportRows();

  private:
    std::vector<ReportRow> reportRows;
};
