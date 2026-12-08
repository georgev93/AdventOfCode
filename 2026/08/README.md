- Time to complete:
  - Part 1: 0:35
  - Part 2: +1:15
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 105.93ms
  - Part 1: 597.89ns
  - Part 2: 106.56ms
- Speed-optimized max heap: 1.742kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 290kB


With Rayon
  - Combined: 20.371ms
  - Part 1: 623.52ns
  - Part 2: 20.054ms

Without Rayon but with quadratic equation
  - Combined: 2.4638us
  - Part 1: 548.32ns
  - Part 2: 1.9546us
