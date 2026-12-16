- Time to complete:
  - Part 1: 1:30
  - Part 2: +many days
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 19.981ms
  - Part 1: 3.473ms
  - Part 2: 19.612ms
- Speed-optimized max heap: 1.033MB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 303kB

