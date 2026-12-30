# Stats

| Day | Combined Time (us) | Size (kB) | RAM (kB) | pt1 solved | pt2 solved |
|-----|--------------------|-----------|----------|------------|------------|
|  01 |              15.1  |      290  |      9.3 |       0:15 |       1:00 |
|  02 |               1.2  |      295  |      4.3 |       0:33 |       0:15 |
|  03 |               5.7  |      292  |     47.0 |       0:50 |       0:35 |
|  04 |           1,037.8  |      293  |    109.1 |       2:36 |       0:03 |
|  05 |          13,258.0  |      306  |    810.3 |       1:30 |       0:25 |
|  06 |             738.8  |      306  |    341.3 |      >3:00 |      >3:00 |
|  07 |           2,846.1  |      322  |   6113.0 |       1:33 |      >3:00 |
|  08 |               2.5  |      290  |      1.7 |       0:35 |       1:15 |
|  09 |          19,981.0  |      303  |   1033.0 |       1:30 |      >3:00 |
|  10 |         323,380.0  |      304  |  73090.0 |       1:45 |      >3:00 |
|  11 |          14,876.0  |      304  |   8079.0 |       0:15 |       ???? |
|  12 |          20,125.0  |      302  |    238.8 |      >3:00 |            |

Total time:  396.267ms

# Day Notes

## 01

Identify most common and least common IDs. Nothing fancy just conditionals.
Hashmap didn't speed anything up

## 02

Candyland. Just ranking, sorting and scoring

## 03

Identifying squares in a grid. Using a point, a point to the bottom right of
it, then seeing if the rotated square exists

## 04

Barcodes. Try repeating patterns that have state (unknowns are resolved in the
pattern when they are encountered)

## 05

Microwave. Part one is trying all three press combos. Part 2 is a breadth first
search, loading into a hashmap and giving up on that path if the value is
already found in the hashmap

## 06

I took a weird approach at this which was slower than other people's approach.

Part 1 was finding the edge nodes, putting those in an "outer layer" group,
removing from the list of connections, and repeating. This builds the grid from
the outside in and has the advantage of categorizing which shell layer each
node is on (useful in part 2).

Part 2 is a middle-out reconstruction of the grid that takes advantage of the
fact that we know which shell layer each node is in. So it starts with the
middle, and plops in the first layer around the middle (not deterministic).
Every layer after that should be deterministic if we constrain its placement
against the already placed nodes. Lastly, we take the three input coordinates
and calculate their relative position to the existing grid, then back calculate
the desired coordinate.

## 07

This was one of the two problems I had to come back to after AOC ended (the
other was day 09). This would have been a very easy problem had I just looked
at is as a linear algebra problem from the get go.

It was just parsing the input requirements into equations, loading those
equations into a structure that can express the problem as a set of equations.
For part 2 we just have to make sure "X" is the first column so the answer is
deterministic (X might get substituted out if we don't do this). But generally
speaking it was just Gaussian elimination and back substitution.

## 08

Password generation.

Part 1 I took the easy route and just generated the password.

Part 2 we need to translate the indices back. This was sped up by treating the
numbers as "Triangle numbers" which can be easily calculated, and reverse
calculated with a quadratic equation.

## 09

The longest problem of the year!

Part 1 was simple enough. Just logic to calculate the forced tiles.

Part 2 I tried for a long time to make a DFS walker. When I got that
implemented, I ran it for 16 hours with no solution. The path that led to
success was looking at pairs of burnt tiles and seeing if putting down one tile
forced another tile, and if either of those tiles created a loop (determined by
walking the loop). If a loop was created prematurely, the other possibility was
used. Then I alternated that "two tile loop detection" move with the move from
part 1 until the problem was solved.

## 10

Solving multiple mazes with common moves.

Part 1 was easy, but could have been easier had I done a better "shortest path
through a maze" move: walking back from the exit one tile at a time with a BFS
(ignoring a path if a tile is encountered that has already been marked). This
is effectively a Dijkstra algorithm with weights of 1.

Part 2 was almost something I could figure out with my own algorithm, but I
never implemented a crucial detail: combined weights of scores. As I tried to
work the problem, I got caught in a few pitfalls, such as "some moves are what
you need to take, and they don't make progress on any of the puzzles!" The
solution, as everyone found, is pretty much exclusively "A*". Each move gets a
score which is the minimum moves needed to reach all exits plus the number of
steps taken so far. Those scored moves get added to a binary tree that always
evaluates the next lowest scoring move first. Easy with A*.

## 11

Conditional instructions forward (pt1) and backward (pt2)

Part 1 was easy. Just parsing and running.

Part 2 involved creating reverse versions of operations and reverse versions of
conditionals (took a long time to implement and was very confusing). Then you
feed in ranges, and those ranges will transpose as they propagate through. The
program blows up unless you can sort and combine ranges between instructions.

This all would have been way easier if I used "inclusive" ranges instead of
exclusive ranges. Like... 1000 times easier to understand.

## 12

Recursive rooms.

Each room becomes a tile based on a list of tiles to use. Repeat the process.
At each room use a BFS/Dijkstra algorithm
