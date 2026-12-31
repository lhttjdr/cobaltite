# B303: reply to the second review

- J: `try.sh` gets a wrapper for which `run` does nothing, so only what Java tells counts; what the translation tells counts where it refuses the program. Control: 157 with J is red with main, "does not tell: a subscript of E is 0", seen "Index -1 out of bounds for length 3".
- The same mixture elsewhere, corrected too:
  - The files of J and K were in the folder of `run`: a file which Java did not write was that of `run`. J starts without them, K removes them before Java.
  - 153 and 156: the words were in the warning before the run as well, in each way. They are now those of the end, "P is called, but it has the address that ...".
  - `check` without expected words, and X, passed when the command panicked: both are red now.
- run, compiled and G have one command each. Of a compiled program only what the program tells counts, or the compiler where it refuses.
