#pragma once

#include <cstdint>
#include <string>
#include <vector>

class FileDigester {
  public:
    explicit FileDigester(const std::string& filename);
    ~FileDigester() {
        this->lines.clear();
    }
    uint32_t numOfLines();
    std::string getLine(uint32_t lineNumber);

  private:
    std::vector<std::string> lines;
};

