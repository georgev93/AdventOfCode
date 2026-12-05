- Time to complete:
  - Part 1: 1:30
  - Part 2: +0:25
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 13.258ms
  - Part 1: 264.43us
  - Part 2: 13.355ms
- Speed-optimized max heap: 810.3kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 306kB

