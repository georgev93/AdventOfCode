- Time to complete:
  - Part 1: 0:33
  - Part 2: +0:15
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 4.1308us
  - Part 1: 0.9746us
  - Part 2: 3.739us
- Speed-optimized max heap: 4.281kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 295kB

After doing it without sort

- Speed-optimized runtime: (criterion benchmark)
  - Combined: 1.159us
  - Part 1: 1.130us
  - Part 2: 0.764us
- Speed-optimized max heap: 3.383kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 290kB

