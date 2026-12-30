#include "file_digest.h"
#include <iostream>
#include <string>

int main(int argc, char* argv[]) { // NOLINT
    std::cout << "HELLO WORLD" << std::endl;

    FileDigester myFile(argv[1]);

    auto* myPairs = myFile.getPairs();
    myPairs->sort();

    uint64_t totalSum = myPairs->getTotal();

    std::cout << "Total size: " << totalSum;
    std::cout << "Similarity Score: " << myPairs->getSimilarityScore();

    delete myPairs;

    return 0;
}

