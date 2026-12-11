acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359


412 -> 460
    Taken: acc = acc + 48 if acc < 460

460 -> 1078
    Taken: acc = 1538 - acc

1078 -> 1031
    Taken: acc = 2109 - acc if acc > 1055

1031 -> 1544
    Taken: acc = acc + 513

1544
    Not Taken: acc = acc + -8 if acc > 1554

1544 -> 2393
    Taken: acc = 3937 - acc

2393 -> 2380
    Taken: acc = 4773 - acc if acc > 2385

2380
    Not Taken: acc = acc + 1 if acc > 2380

2380 -> 2385
    Taken: acc = 4765 - acc if acc < 2382

2385
    Not Taken: acc = acc + -1 if acc < 2384

2385
    Not Taken: acc = 4769 - acc if acc < 2385

2385 -> 2026
    Taken: acc = acc + -359
