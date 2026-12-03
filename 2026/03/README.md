- Time to complete:
  - Part 1: 0:50
  - Part 2: +0:35
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 10.953ms
  - Part 1: 180.59us
  - Part 2: 10.760ms
- Speed-optimized max heap: 46.98kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 292kB

Optimized to rule out certain rotated squares that would be outside the boundaries

- Speed-optimized runtime: (criterion benchmark)
  - Combined: 5.664ms
  - Part 1: 159.94us
  - Part 2: 5.665ms
