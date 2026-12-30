# What cobc shows on the screen

`measure.py` compiles small programs with cobc 3.2 and executes each in a terminal of
its own (tmux, 25 lines of 80 columns), types keys into it, and writes down what is on
the screen after each stage of keys. The records here are what it wrote, and the tests of
the screens of GnuCOBOL (`crates/cobaltite-interp/tests/screens_gnucobol.rs`) check our
interpreter against them without a terminal.

    python3 measure.py cases.txt [NAME...] > gnucobol.out
    COBC_FLAGS=-std=ibm python3 measure.py cases.txt > gnucobol-ibm.out
    COBC_FLAGS=-std=mf  python3 measure.py cases.txt > gnucobol-mf.out
    COBC_FLAGS=-std=cobol85 python3 measure.py cases.txt > gnucobol-cobol85.out    # and so for mvs, acu, rm, gcos

It needs cobc with curses (`cobc --info` says "extended screen I/O"), tmux and Python 3.
A program ends after at most 60 seconds, and files are limited in size.

`timeout-keys.sh` measures when an `ACCEPT` with `TIMEOUT` ends after a key; `timeout-keys.out` is what it wrote.

## Cases

`cases.txt` has one case after each line `## NAME`. A line `@PART text` begins a part,
and lines after it which do not begin with `@` or `##` belong to it.

- `@special` – what goes into `SPECIAL-NAMES`, without its end point.
- `@data` – the `WORKING-STORAGE SECTION`.
- `@screen` – the `SCREEN SECTION`.
- `@code` – the `PROCEDURE DIVISION`. The program then waits (`CALL 'C$SLEEP' USING 99`),
  so that the screen is still there when the last picture is taken.
- `@keys` – what is typed, in stages divided by `|`. Text is typed as it is; keys have
  names in braces: `{Enter}`, `{Tab}`, `{BackTab}`, `{Left}`, `{Right}`, `{Up}`, `{Down}`,
  `{Home}`, `{End}`, `{Backspace}`, `{Delete}`, `{Insert}`, `{Esc}`, `{PgUp}`, `{PgDn}`,
  `{space}`, `{F1}` to `{F24}` (`{F13}` is shift with F1), and `{CtrlHome}`, `{CtrlEnd}`, `{CtrlT}`.
- `@env` – settings of the environment for the program, such as `COB_SCREEN_EXCEPTIONS=Y`.
- `@wait` – seconds to wait after the first stage (for `TIMEOUT`).
- `@flags` – more options for cobc.

The source is in free format.

## Records

For each case: `## NAME`, then either `refused: ` and the first error of cobc, or a
picture after each stage. Stage 0 is before any key.

    --- STAGE [bell N]
    cursor LINE,COLUMN
    |text of line 1
    |text of line 2 ...
    LINE,FIRST-LAST: FOREGROUND on BACKGROUND [blink] [bold] [dim] [reverse] [underline]

`bell N` says how often the terminal rang in this stage. Lines at the end which are
empty are left out, and so are spaces at the end of a line. The last lines are the runs
of cells which do not look as usual (7 on 0, nothing else), with the numbers of colours of
COBOL (0 black, 1 blue, 2 green, 3 cyan, 4 red, 5 magenta, 6 brown, 7 white; 8 to 15 are
the bright ones). At the end, after a line `---`, comes what the program wrote to
`SYSERR`, each line after `>`: that is how the cases show the contents of items, the
`CRT STATUS` and the cursor.
