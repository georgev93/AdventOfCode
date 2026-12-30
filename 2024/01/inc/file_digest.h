#pragma once

#include "pairs.h"
#include <string>
#include <vector>

class FileDigester {
  public:
    explicit FileDigester(const std::string& filename);
    PairList* getPairs();

  private:
    static Pair lineToPair(const std::string& line);

    std::vector<std::string> lines;
};

