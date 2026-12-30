#pragma once

#include <cstdint>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>

class Digester {
  public:
    virtual ~Digester();
    [[nodiscard]] uint16_t numOfLines() const;
    [[nodiscard]] std::string getLine(uint16_t lineNumber) const;
    void readInStream(std::istream* inputStream);

  protected:
    uint16_t _numOfLines = 0;
    std::vector<std::string> _lines;
};

class FileDigester : public Digester {
  public:
    explicit FileDigester(const std::string& filename);
};

class StringDigester : public Digester {
  public:
    explicit StringDigester(const std::string* stringBlock);
};

