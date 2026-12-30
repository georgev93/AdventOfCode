#pragma once

#include <iostream>
#include <istream>
#include <string>
#include <vector>

using multEquation_t = union {
    unsigned int array[3];
    struct { // NOLINT
        unsigned int leftNum;
        unsigned int rightNum;
        unsigned int product;
    };
};

class MulExtractor {
  public:
    explicit MulExtractor(const std::string& input);
    unsigned int getResult();

  private:
    std::vector<multEquation_t> multTable;
};

class Crawler {
  public:
    explicit Crawler(std::istream* inputStream, bool* externEnableFlag);
    std::vector<multEquation_t> getMultPairs();

  private:
    using decode_mult_state_t = enum {
        waiting,
        mul_m,
        mul_u,
        mul_l,
        mul_leftParen,
        mul_num,
        mul_comma,
        mul_secondNum,
        en_d,
        en_o,
        en_n,
        en_apos,
        en_t,
        en_leftParen,
        en_n_leftParen
    };

    void loadMultEquationToTable();
    void clearNumStrings();

    bool* enableFlag;

    std::string leftNum;
    std::string rightNum;

    decode_mult_state_t state;
    std::vector<multEquation_t> multTable;
};
