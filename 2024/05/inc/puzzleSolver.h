#pragma once

#include "file_digest.h"
#include "pages.h"
#include "rules.h"

#include <cstdint>
#include <string>
#include <vector>

class PuzzleSolver {
  public:
    explicit PuzzleSolver(const Digester& digest);
    unsigned int getResult();

  private:
    Rules puzzleRules;
    std::vector<Pages> setsOfPages;
};
