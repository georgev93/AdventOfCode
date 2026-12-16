- Time to complete:
  - Part 1: 1:45
  - Part 2: +almost a day
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 323.38ms
  - Part 1: 98.087us
  - Part 2: 344.08ms
- Speed-optimized max heap: 73.09MB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 304kB

