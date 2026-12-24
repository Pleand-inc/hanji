# The seeds

Those of `address/` and `opening/` are written by hand, without a line end at the end of a file. Those of `read/` and `evaluate/` were found by a run of 8 hours.

- `address/` is for the target `address`. The first three bytes choose the columns of the terminal, less two, and the row and the column in which an address is looked for. The text of the terminal follows.
- `opening/` holds an address of each kind for the target `opening`.
- `read/` holds a file for the target `read`: one with an error of reading that stands after 100 other failures, which are the most that a reading tells.
- `evaluate/` holds choices of a program for the target `evaluate`: a program that keeps much, of which the memory that the allocator held after it was freed passed the limit of a run, and the one that ran when the limit was passed.
