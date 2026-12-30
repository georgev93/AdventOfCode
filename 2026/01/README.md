- Time to complete:
  - Part 1: 0:15
  - Part 2: 1:11
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 15.066us
  - Part 1: 15.211us
  - Part 2: 18.707us
- Speed-optimized max heap: 9.328kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 290kB

Should have used a hash map or something. Maybe a binary tree. The functional
method worked great for part 1, but man it bit me on part 2. Keeping track of
the lowest three doesn't work when you need to add a new entry to the lowest
three... you have to pull from not the lowest three

Looks like the pain wasn't for nothing! I tried with a NoHash HashMap. It was
fast to implement, but here are the stats:

- Speed-optimized runtime: (criterion benchmark)
  - Combined: 38.745us
  - Part 1: 40.042us
  - Part 2: 39.450us
- Speed-optimized max heap: 51.20kB (`valgrind --trace-children=yes --tool=massif [PROG] && ms_print massif.out.* | head -40`)
- Size-optimized executable size: 299kB

Tried avoiding sorting and... even slower some how. It just searches for the
lowest three times and highest three times

With better parsing:
- Speed-optimized runtime: (criterion benchmark)
  - Combined: 15.256us
  - Part 1: 6.562us
  - Part 2: 7.873us

