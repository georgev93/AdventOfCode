- Time to complete:
  - Part 1: >3:00
  - Part 2: +The whole day
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 738.76us
  - Part 1: 488.91us
  - Part 2: 674.75us
- Speed-optimized max heap: 341.3kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 306kB

