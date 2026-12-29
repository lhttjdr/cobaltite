---
id: T1009
title: Micro Focus - CBL_ALLOC_MEM and CBL_FREE_MEM
short: MF：内存分配库例程
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-t1009-alloc-mem
branch: t1009-alloc-mem
depends: [T0988]
claims: [library routines of cobaltite-interp, native, Java]
progress: 0
batch: 297
---

## Brief

HRLHLHEXAM04 (EXIT PROGRAM RETURNING a pointer) needs CBL_ALLOC_MEM, which run and compiled do not have; Java also refuses its LINKAGE records. Pages of the call-by-name routines, flags, status, sizes; memory reached by SET ADDRESS OF; CBL_FREE_MEM; then see which other CBL_ routines the examples in ~/.cobaltite/patches/examples/micro-focus.tsv use and which of them are missing, as a list with estimates.

## Log

- 2026-12-29 22:18 pm: step 1: case table, reviewed before the code.

## Time

## Result

## Notes for others

- 2026-12-29 07:22 manual-researcher: evidence is in commit c801085f7 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-alloc-mem and #mf-refmod-beyond.
  Cases to pin:
  - HRLHLHEXAM04 (ED 11.0 ja, with link-size): "Contents of new area: Hello!" and 58 spaces (worked out, the page shows no output).
  - status 0 in RETURNING and in RETURN-CODE; 157 when there is no memory; 181 for bit 1 with bit 2 or 3 (prcblr of Server Express 2.0).
  - memory freed by CANCEL without bit 2, kept with bit 2; CBL_FREE_MEM by value.
  - not told: size 0; CBL_FREE_MEM of a null, freed or foreign pointer.
  - reference modification behind a LINKAGE item: with NOSSRANGE (default) and SSRANGE"1" the bytes at the address, inside the memory (HRLHLHCLANU045F005, HRCDRHCDIR6Q); with SSRANGE"2" and "3" an error (COBRT232); NOBOUND and NOCHECK do not matter for it (HRCDRHCDIR1H, HRCDRHCDIR8E); leaving the memory, or an item of WORKING-STORAGE: undefined.

### PM, 2026-12-29

Research accepted (c801085f7). Size 0 and the freeing of a null, freed or foreign pointer are registered points, refused by default. The rule on reference modification is T1017. The list of other missing CBL_ routines is still to be made.

### Library routines which Cobaltite does not have (manual-researcher, 2026-12-29 07:35)

None of the 229 CBL_ and PC_ routines below is executed: the crates have no CALL of one, only names for the detection of the dialect. Today, by the build of 2026-12-29 00:53 with `--dialect MF`, tried with CBL_TOUPPER, CBL_ALLOC_MEM and PC_PRINT_FILE, the others by reading:

- run is loud, but only when it reaches the CALL: `there is no program "CBL_TOUPPER"`, exit 3, after the output of the statements before it. The message does not say that it is a library routine which is not supported.
- **silent with ON EXCEPTION:** the program takes that branch and ends with exit 0.
- **silent in check, `check --for run,compile,java` and lint:** no finding, "complete": true.
- by number: `X"AF"` has function 1 for some keys, else a clear refusal. `X"E5"`, `X"91"` and `X"F4"` stop with "bytes X'E5' at offset 0 are no character of UTF-8", which misleads.
- compiled programs and Java were not tried.

136 routines whose page or a list with their purpose is in reference/:

| Routine | Page (Enterprise Developer 11.0) | Read in | Purpose |
| --- | --- | --- | --- |
| `CBL_ALLOC_DYN_MEM` | HRCLRHCALL1A | prcblr of server-express-2.0 | Allocates memory, and can tie it to the calling program. |
| `CBL_ALLOC_MEM` | HRCLRHCALL1B | prcblr of server-express-2.0 | Dynamically allocates memory. |
| `CBL_AND` | HRCLRHCALL1E | prcblr of server-express-2.0 | Does a logical AND between the bits of two data items. |
| `CBL_CFGREAD_DYNFH` | HRCLRHCALLAH | HRCLRHCALL0A of enterprise-developer-11.0-ja | Says whether the file handler reads the configuration of configurable custom file handlers again. |
| `CBL_CFGREAD_EXTFH` | HRCLRHCALL1G | HRCLRHCALL0A of enterprise-developer-11.0-ja | Makes the file handler read its configuration file again. |
| `CBL_CHANGE_DIR` | HRCLRHCALL1H | fhdire of server-express-2.0 | Changes the current directory. |
| `CBL_CHECK_FILE_EXIST` | HRCLRHCALL1I | fhdire of server-express-2.0 | Checks whether a file exists and returns details if it does. |
| `CBL_CLEAR_SCR` | HRCLRHCALL1J | uicblr of object-cobol-4.1 | Clears the whole screen to a specified character and attribute. |
| `CBL_CLOSE_FILE` | HRCLRHCALL1K | fhbyte of server-express-2.0 | Closes a file opened for byte-stream operations. |
| `CBL_CLOSE_VFILE` | HRCLRHCALL1L | prcblr of server-express-2.0 | Closes a heap. |
| `CBL_COPY_FILE` | HRCLRHCALL1M | fhdire of server-express-2.0 | Copies a file. |
| `CBL_CREATE_DIR` | HRCLRHCALL1N | fhdire of server-express-2.0 | Creates a subdirectory. |
| `CBL_CREATE_FILE` | HRCLRHCALL1O | fhbyte of server-express-2.0 | Creates a file for byte-stream operations. |
| `CBL_CULL_RUN_UNITS` | HRCLRHCALL1P | prcblr of server-express-2.0 | Clears any dead run-units. |
| `CBL_DEBUGBREAK` | HRCLRHCALL1Q | udcblr of server-express-4.0-sp2 (classic) | Lets a program start Animator. |
| `CBL_DELETE_DIR` | HRCLRHCALL1R | fhdire of server-express-2.0 | Deletes a directory. The directory is deleted only if it is empty. |
| `CBL_DELETE_FILE` | HRCLRHCALL1S | fhdire of server-express-2.0 | Deletes a file. |
| `CBL_DIR_SCAN_END` | HRCLRHCALL7H | HRCLRHCALL0A of enterprise-developer-11.0-ja | Ends the search. |
| `CBL_DIR_SCAN_READ` | HRCLRHCALL7I | HRCLRHCALL0A of enterprise-developer-11.0-ja | Finds the next entry of the search. |
| `CBL_DIR_SCAN_START` | HRCLRHCALL7G | HRCLRHCALL0A of enterprise-developer-11.0-ja | Begins a search for files or directories. |
| `CBL_EQ` | HRCLRHCALL1T | prcblr of server-express-2.0 | Does a logical EQUIVALENCE between the bits of two data items. |
| `CBL_ERROR_PROC` | HRCLRHCALL1U | prcblr of server-express-2.0 | Installs or removes an error procedure to be invoked automatically when a run-time system error occurs. |
| `CBL_EXEC_RUN_UNIT` | HRCLRHCALL21 | prcblr of server-express-2.0 | Creates an asynchronous run-unit. |
| `CBL_EXIT_PROC` | HRCLRHCALL22 | prcblr of server-express-2.0 | Installs or removes a closedown procedure to be invoked automatically when the application terminates. |
| `CBL_FFND_REPORT` | none | udcblr of server-express-4.0-sp2 (classic) | Lets a program start FaultFinder. |
| `CBL_FILENAME_CONVERT` | HRCLRHCALL23 | HRCLRHCALL0A of enterprise-developer-11.0-ja | Converts a file name between space-terminated and null-terminated. |
| `CBL_FILENAME_MAX_LENGTH` | HRCLRHCALL24 | HRCLRHCALL0A of enterprise-developer-11.0-ja | Gives the longest file name which the system can handle. |
| `CBL_FLUSH_FILE` | HRCLRHCALL25 | fhbyte of server-express-2.0 | Ensures all file buffers for a file are written to disk. This includes both run-time system buffers and operating system buffers. |
| `CBL_FREE_DYN_MEM` | HRCLRHCALL26 | prcblr of server-express-2.0 | Frees memory dynamically allocated by the CBL_ALLOC_DYN_MEM routine. |
| `CBL_FREE_MEM` | HRCLRHCALL27 | prcblr of server-express-2.0 | Frees dynamically allocated memory. |
| `CBL_FREE_RECORD_LOCK` | none | fhbyte of server-express-2.0 | Releases a record lock on a file. |
| `CBL_GET_CSR_POS` | HRCLRHCALL2B | uicblr of object-cobol-4.1 | Returns the cursor position. |
| `CBL_GET_CURRENT_DIR` | HRCLRHCALL2C | fhdire of server-express-2.0 | Returns the current directory. |
| `CBL_GET_KBD_STATUS` | HRCLRHCALL2E | uicblr of object-cobol-4.1 | Checks whether there is a character waiting to be read from the keyboard. |
| `CBL_GET_MOUSE_MASK` | HRCLRHCALL2F | uicblr of object-cobol-4.1 | Returns the mouse event mask. |
| `CBL_GET_MOUSE_POSITION` | HRCLRHCALL2G | uicblr of object-cobol-4.1 | Returns the screen position of the mouse pointer. |
| `CBL_GET_MOUSE_STATUS` | HRCLRHCALL2H | uicblr of object-cobol-4.1 | Finds out the number of events in the queue. |
| `CBL_GET_OS_INFO` | HRCLRHCALL2I | prcblr of server-express-2.0 | Returns information about the current operating system and environment. |
| `CBL_GET_PROGRAM_INFO` | HRCLRHCALL2J | prcblr of server-express-2.0 | Returns information for a named program, or a program in the current call stack. |
| `CBL_GET_RECORD_LOCK` | HRCLRHCALL2K | fhbyte of server-express-2.0 | Acquires a record lock on a file. |
| `CBL_GET_SCR_GRAPHICS` | HRCLRHCALL2L | HRCLRHCALL10 of visual-cobol-8.0-ja | Gives the codes of graphics characters, independent of the operating system. |
| `CBL_GET_SCR_LINE_DRAW` | HRCLRHCALL2M | HRCLRHCALL10 of visual-cobol-8.0-ja | Gives a table of the values for line-draw characters. |
| `CBL_GET_SCR_SIZE` | HRCLRHCALL2N | HRCLRHCALL10 of visual-cobol-8.0-ja | Gives information on the size of the screen. |
| `CBL_GET_SHMEM_PTR` | HRCLRHCALL2O | prconc of server-express-2.0 | Reads a named value. |
| `CBL_HIDE_MOUSE` | HRCLRHCALL2P | uicblr of object-cobol-4.1 | Makes the mouse pointer invisible. |
| `CBL_IMP` | HRCLRHCALL2Q | prcblr of server-express-2.0 | Does a logical IMPLIES between the bits of two data items. |
| `CBL_INIT_MOUSE` | HRCLRHCALL2R | uicblr of object-cobol-4.1 | Initializes mouse support. This routine must be called before other mouse routines can be called. |
| `CBL_JOIN_FILENAME` | HRCLRHCALL2S | fhdire of server-express-2.0 | Joins path, basename and extension to a file name. |
| `CBL_LOCATE_FILE` | HRCLRHCALL2T | fhdire of server-express-2.0 | Expands an environment variable in a file name; tells where OPEN INPUT would find the file. |
| `CBL_NLS_CLOSE_MSG_FILE` | HRCLRHCALL3A | prcblr of server-express-2.0 | Closes a National Language Support (NLS) message file. |
| `CBL_NLS_COMPARE` | HRCLRHCALL3B | prcblr of server-express-2.0 | Compares two strings. |
| `CBL_NLS_INFO` | HRCLRHCALL3C | prcblr of server-express-2.0 | Gets/sets national language information. |
| `CBL_NLS_OPEN_MSG_FILE` | HRCLRHCALL3D | prcblr of server-express-2.0 | Open a National Language Support (NLS) message catalog. |
| `CBL_NLS_READ_MSG` | HRCLRHCALL3E | prcblr of server-express-2.0 | Read a message from a National Language Support (NLS) message catalog. |
| `CBL_NOT` | HRCLRHCALL3F | prcblr of server-express-2.0 | Does a logical NOT on the bits of a data item. |
| `CBL_OPEN_FILE` | HRCLRHCALL3G | fhbyte of server-express-2.0 | Opens an existing file for byte-stream operations. |
| `CBL_OPEN_VFILE` | HRCLRHCALL3H | prcblr of server-express-2.0 | Opens a heap. |
| `CBL_OR` | HRCLRHCALL3I | prcblr of server-express-2.0 | Does a logical OR between the bits of two data items. |
| `CBL_PUT_SHMEM_PTR` | HRCLRHCALL3J | prconc of server-express-2.0 | Creates or updates a named value. |
| `CBL_READ_DIR` | none | fhdire of server-express-2.0 | Returns the current directory or path. |
| `CBL_READ_FILE` | HRCLRHCALL3K | fhbyte of server-express-2.0 | Reads bytes from a file. |
| `CBL_READ_KBD_CHAR` | HRCLRHCALL3L | uicblr of object-cobol-4.1 | Waits until a character is typed and then reads it with no echo. |
| `CBL_READ_MOUSE_EVENT` | HRCLRHCALL3M | uicblr of object-cobol-4.1 | Reads the mouse event queue and returns information about an event. |
| `CBL_READ_SCR_ATTRS` | HRCLRHCALL3N | uicblr of object-cobol-4.1 | Reads a string of attributes from the screen. |
| `CBL_READ_SCR_CHARS` | HRCLRHCALL3O | uicblr of object-cobol-4.1 | Reads a string of characters from the screen. |
| `CBL_READ_SCR_CHATTRS` | HRCLRHCALL3P | HRCLRHCALL10 of visual-cobol-8.0-ja | Reads a string of characters and their attributes from the screen. |
| `CBL_READ_VFILE` | HRCLRHCALL3Q | prcblr of server-express-2.0 | Reads bytes from a heap. |
| `CBL_RENAME_FILE` | HRCLRHCALL3R | fhdire of server-express-2.0 | Changes the name of a file. |
| `CBL_SCR_ALLOCATE_COLOR` | HRCLRHCALL3S | uiattr of server-express-4.0-sp2 | Gives the index in the system colormap for RGB values. |
| `CBL_SCR_ALLOCATE_VC_COLOR` | HRCLRHCALL3T | prmigr of object-cobol-4.1 | Store colors in the virtual colormap. |
| `CBL_SCR_CREATE_VC` | HRCLRHCALL3U | prmigr of object-cobol-4.1 | Create an alternative colormap. |
| `CBL_SCR_DESTROY_VC` | HRCLRHCALL3V | prmigr of object-cobol-4.1 | Reinstate the system colormap. |
| `CBL_SCR_GET_ATTRIBUTES` | HRCLRHCALL3X | uiattr of server-express-4.0-sp2 | Reads entries of the attribute table. |
| `CBL_SCR_GET_ATTR_INFO` | HRCLRHCALL3W | uiattr of server-express-4.0-sp2 | Gives information on the display and its colours. |
| `CBL_SCR_NAME_TO_RGB` | HRCLRHCALL3Y | uiattr of server-express-4.0-sp2 | Translates the name of a colour to RGB values. |
| `CBL_SCR_QUERY_COLORMAP` | HRCLRHCALL3Z | uiattr of server-express-4.0-sp2 | Gives the RGB values of colormap entries. |
| `CBL_SCR_SET_ATTRIBUTES` | HRCLRHCALL44 | uiattr of server-express-4.0-sp2 | Sets the characters and colours of COBOL attributes. |
| `CBL_SCR_SET_PC_ATTRIBUTES` | HRCLRHCALL45 | prcblr of server-express-2.0 | Sets up the current COBOL attribute table so as to emulate, as closely as possible, the IBM-PC attribute table. |
| `CBL_SET_CSR_POS` | HRCLRHCALL4A | uicblr of object-cobol-4.1 | Moves the cursor. |
| `CBL_SET_MOUSE_MASK` | HRCLRHCALL4B | uicblr of object-cobol-4.1 | Sets the mouse event mask. |
| `CBL_SET_MOUSE_POSITION` | none | uicblr of object-cobol-4.1 | Moves the mouse pointer. |
| `CBL_SHOW_MOUSE` | HRCLRHCALL4C | uicblr of object-cobol-4.1 | Makes the mouse pointer visible. |
| `CBL_SPLIT_FILENAME` | HRCLRHCALL4D | HRCLRHCALL0A of enterprise-developer-11.0-ja | Splits a file name into path, basename and extension. |
| `CBL_SUBSYSTEM` | HRCLRHCALL4E | prcblr of server-express-2.0 | Declares or deallocates subsystems. |
| `CBL_SWAP_SCR_CHATTRS` | HRCLRHCALL4F | uicblr of object-cobol-4.1 | Swaps a string of characters and their attributes with a string from the screen. |
| `CBL_TERM_MOUSE` | HRCLRHCALL4G | uicblr of object-cobol-4.1 | Terminates mouse support, releasing internal resources. |
| `CBL_TEST_RECORD_LOCK` | HRCLRHCALL4H | fhbyte of server-express-2.0 | Tests for an existing record lock on a file. |
| `CBL_THREAD_CREATE` | HRCLRHCALL4I | mtwrit of server-express-4.0-sp2 | Creates a thread. |
| `CBL_THREAD_DETACH` | HRCLRHCALL4K | mtwrit of server-express-4.0-sp2 | Detaches a thread handle. |
| `CBL_THREAD_EXIT` | HRCLRHCALL4L | mtwrit of server-express-4.0-sp2 | Ends the running thread. |
| `CBL_THREAD_IDDATA_ALLOC` | HRCLRHCALL4M | mtwrit of server-express-4.0-sp2 | Allocates identification data of a thread. |
| `CBL_THREAD_IDDATA_GET` | HRCLRHCALL4N | mtwrit of server-express-4.0-sp2 | Gives the identification data of a thread. |
| `CBL_THREAD_KILL` | HRCLRHCALL4O | mtwrit of server-express-4.0-sp2 | Ends another thread. |
| `CBL_THREAD_LIST_END` | HRCLRHCALL4P | mtwrit of server-express-4.0-sp2 | Ends the list of threads. |
| `CBL_THREAD_LIST_NEXT` | HRCLRHCALL4Q | mtwrit of server-express-4.0-sp2 | Gives the next thread of the list. |
| `CBL_THREAD_LIST_START` | HRCLRHCALL4R | mtwrit of server-express-4.0-sp2 | Begins a list of the known threads. |
| `CBL_THREAD_PROG_LOCK` | HRCLRHCALL4T | mtwrit of server-express-4.0-sp2 | Takes the lock of a program, for its first initialization. |
| `CBL_THREAD_PROG_UNLOCK` | HRCLRHCALL4U | mtwrit of server-express-4.0-sp2 | Gives the lock of a program back. |
| `CBL_THREAD_SELF` | HRCLRHCALL4W | mtwrit of server-express-4.0-sp2 | Gives the handle of the running thread. |
| `CBL_THREAD_WAIT` | HRCLRHCALL50 | mtwrit of server-express-4.0-sp2 | Waits for a thread. |
| `CBL_TOLOWER` | HRCLRHCALL52 | prcblr of server-express-2.0 | Converts a string of letters to lower case. |
| `CBL_TOUPPER` | HRCLRHCALL53 | prcblr of server-express-2.0 | Converts a string of letters to upper case. |
| `CBL_WRITE_FILE` | HRCLRHCALL57 | fhbyte of server-express-2.0 | Writes bytes to a file. |
| `CBL_WRITE_SCR_ATTRS` | HRCLRHCALL58 | uicblr of object-cobol-4.1 | Writes a string of attributes to the screen. |
| `CBL_WRITE_SCR_CHARS` | HRCLRHCALL59 | HRCLRHCALL10 of visual-cobol-8.0-ja | Writes a string of characters to the screen. |
| `CBL_WRITE_SCR_CHARS_ATTR` | HRCLRHCALL5A | uicblr of object-cobol-4.1 | Writes a string of characters to the screen, giving them all the same attribute. |
| `CBL_WRITE_SCR_CHATTRS` | HRCLRHCALL5B | HRCLRHCALL10 of visual-cobol-8.0-ja | Writes a string of characters and their attributes to the screen. |
| `CBL_WRITE_SCR_N_ATTR` | HRCLRHCALL5C | uicblr of object-cobol-4.1 | Writes a specified attribute to a string of positions on the screen. |
| `CBL_WRITE_SCR_N_CHAR` | HRCLRHCALL5D | uicblr of object-cobol-4.1 | Writes a specified character to a string of positions on the screen. |
| `CBL_WRITE_SCR_N_CHATTR` | HRCLRHCALL5E | uicblr of object-cobol-4.1 | Writes a specified character and attribute to a string of positions on the screen. |
| `CBL_WRITE_SCR_TTY` | HRCLRHCALL5F | uicblr of object-cobol-4.1 | Writes a string of characters to the screen starting at the current position and scrolling. |
| `CBL_WRITE_VFILE` | HRCLRHCALL5G | prcblr of server-express-2.0 | Writes bytes to a heap. |
| `CBL_XOR` | HRCLRHCALL5H | prcblr of server-express-2.0 | Does a logical XOR between the bits of two data items. |
| `CBL_YIELD_RUN_UNIT` | HRCLRHCALL5I | prcblr of server-express-2.0 | Yields the remainder of a run-unit's time-slice. |
| `PC_FIND_DRIVES` | HRCLRHCALL5Q | fhdire of object-cobol-4.1.20-unix | Returns all the valid drives on a PC. |
| `PC_GET_MOUSE_SHAPE` | none | uicblr of object-cobol-4.1 | Returns information about the shape of the mouse pointer. |
| `PC_PRINTER_CLOSE` | HRCLRHCALL5S | prcblr of object-cobol-4.1 | Closes a previously opened printer channel. |
| `PC_PRINTER_CONTROL` | HRCLRHCALL5T | prcblr of object-cobol-4.1 | Sends a print command to a printer. |
| `PC_PRINTER_FREE_BMP` | HRCLRHCALL5X | prcblr of object-cobol-4.1 | Frees a bitmap from memory, releasing its image and palette back to the operating system. |
| `PC_PRINTER_INFO` | HRCLRHCALL60 | prcblr of object-cobol-4.1 | Returns a native HDC, HPS, and other information that can be used to enhance the printing of a document by calling native graphics functions. |
| `PC_PRINTER_LOAD_BMP` | HRCLRHCALL61 | prcblr of object-cobol-4.1 | Loads a bitmap into memory ready for the PC_PRINTER_WRITE_BMP function. |
| `PC_PRINTER_OPEN` | HRCLRHCALL62 | prcblr of object-cobol-4.1 | Opens a printer channel, giving it a document title, and optionally displaying the dialog boxes for printer control, font selection, and. |
| `PC_PRINTER_SET_COLOR` | HRCLRHCALL64 | prcblr of object-cobol-4.1 | Sets the color on the printer. |
| `PC_PRINTER_SET_FONT` | HRCLRHCALL66 | prcblr of object-cobol-4.1 | Sets the font on the printer. |
| `PC_PRINTER_WRITE` | HRCLRHCALL67 | prcblr of object-cobol-4.1 | Writes a text string to the printer. |
| `PC_PRINTER_WRITE_BMP` | HRCLRHCALL68 | prcblr of object-cobol-4.1 | Write a loaded bitmap to a printer at a specified position with a given size. |
| `PC_PRINT_FILE` | HRCLRHCALL5R | prcblr of object-cobol-4.1 | Sends the specified file to the printer. |
| `PC_READ_DRIVE` | HRCLRHCALL69 | fhdire of object-cobol-4.1.20-unix | Returns the current default drive letter. |
| `PC_SET_DRIVE` | HRCLRHCALL6A | fhdire of object-cobol-4.1.20-unix | Sets the default drive letter. |
| `PC_SET_MOUSE_HIDE_AREA` | none | uicblr of object-cobol-4.1 | Defines an area ("collision area") where the mouse is to be invisible. |
| `PC_SET_MOUSE_SHAPE` | none | uicblr of object-cobol-4.1 | Sets the shape of the mouse pointer. |
| `PC_TEST_PRINTER` | none | prcblr of object-cobol-4.1 | Returns information about the status of a printer. |
| `PC_WIN_ABOUT` | none | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Provides an "About" box for a Windows application. |
| `PC_WIN_HANDLE` | HRCLRHCALL76 | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Returns the handle of the window used for screen I/O. |
| `PC_WIN_INIT` | HRCLRHCALL6C | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Returns the four Windows startup values. |
| `PC_WIN_YIELD` | none | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Processes all outstanding Windows messages that have been sent to an application that is running but does not yield to Windows. |

93 routines of which only the title is in reference/ (toc.tsv of Enterprise Developer 11.0), so the purpose is not given here: `CBL_ABORT_RUN_UNIT` (HRCLRHCALL19), `CBL_ALLOC_SHMEM` (HRCLRHCALL1C), `CBL_ALLOC_THREAD_MEM` (HRCLRHCALL1D), `CBL_CANCEL` (HRCLRHCALL78), `CBL_CANCEL_PROC` (HRCLRHCALL1F), `CBL_CODESET_SET_MAPPING` (GUID-42BAFA47-2659-45E4-B8D2-73824B73511E), `CBL_CREATE_CORE` (GUID-D692AA36-38BE-476A-A428-E460CCF092A7), `CBL_CREATE_STACKDUMP` (GUID-F665E85D-0FF2-4F9A-9576-2822AB51A6DC), `CBL_CTF_COMP_PROPERTY_GET` (HRCLRHCALL7R), `CBL_CTF_COMP_PROPERTY_SET` (HRCLRHCALL7S), `CBL_CTF_DEST` (HRCLRHCALL83), `CBL_CTF_EMITTER_PROPERTY_GET` (HRCLRHCALL7T), `CBL_CTF_EMITTER_PROPERTY_SET` (HRCLRHCALL7U), `CBL_CTF_LEVEL` (HRCLRHCALL7V), `CBL_CTF_TRACE` (HRCLRHCALL7W), `CBL_CTF_TRACER_GET` (HRCLRHCALL7X), `CBL_CTF_TRACER_LEVEL_GET` (HRCLRHCALL7Y), `CBL_CTF_TRACER_NOTIFY` (HRCLRHCALL7Z), `CBL_DEBUG_START` (HRCLRHCALL7E), `CBL_DEBUG_STOP` (HRCLRHCALL7F), `CBL_EVENT_CLEAR` (HRCLRHCALL1W), `CBL_EVENT_CLOSE` (HRCLRHCALL1X), `CBL_EVENT_OPEN_INTRA` (HRCLRHCALL1Y), `CBL_EVENT_POST` (HRCLRHCALL1Z), `CBL_EVENT_WAIT` (HRCLRHCALL20), `CBL_FREE_SHMEM` (HRCLRHCALL29), `CBL_FREE_THREAD_MEM` (HRCLRHCALL2A), `CBL_GET_ERROR_INFO` (GUID-32E1D4D0-8375-435A-9527-3B9FB5AFD93B), `CBL_GET_EXIT_INFO` (HRCLRHCALL2D), `CBL_MANAGED_SESSION_GET_USERDATA` (GUID-A9CF198B-0C1B-47C5-B9DA-AE447CC63E64), `CBL_MANAGED_SESSION_SET_USERDATA` (GUID-CB920D5F-D90A-4153-9981-F15ECE0A5E55), `CBL_MEM_STRATEGY` (HRCLRHCALL7N), `CBL_MEM_VALIDATE` (HRCLRHCALL7O), `CBL_MONITOR_BROWSE` (HRCLRHCALL2U), `CBL_MONITOR_BROWSE_TO_READ` (HRCLRHCALL2V), `CBL_MONITOR_BROWSE_TO_WRITE` (HRCLRHCALL2W), `CBL_MONITOR_CLOSE` (HRCLRHCALL2X), `CBL_MONITOR_OPEN_INTRA` (HRCLRHCALL2Y), `CBL_MONITOR_READ` (HRCLRHCALL2Z), `CBL_MONITOR_RELEASE` (HRCLRHCALL30), `CBL_MONITOR_UNBROWSE` (HRCLRHCALL31), `CBL_MONITOR_UNREAD` (HRCLRHCALL32), `CBL_MONITOR_UNWRITE` (HRCLRHCALL33), `CBL_MONITOR_WRITE` (HRCLRHCALL34), `CBL_MONITOR_WRITE_TO_BROWSE` (HRCLRHCALL35), `CBL_MUTEX_ACQUIRE` (HRCLRHCALL36), `CBL_MUTEX_CLOSE` (HRCLRHCALL37), `CBL_MUTEX_OPEN_INTRA` (HRCLRHCALL38), `CBL_MUTEX_RELEASE` (HRCLRHCALL39), `CBL_RUNTIME_ERROR` (GUID-82D0457D-27C6-4356-8977-62BDADB6FA9E), `CBL_SCR_RESTORE` (HRCLRHCALL40), `CBL_SCR_RESTORE_ATTRIBUTES` (HRCLRHCALL41), `CBL_SCR_SAVE` (HRCLRHCALL42), `CBL_SCR_SAVE_ATTRIBUTES` (HRCLRHCALL43), `CBL_SCR_SET_KEISEN_COLOR` (GUID-5CC17AE6-CE89-4E07-B69F-6D536B47CB42), `CBL_SEMAPHORE_ACQUIRE` (HRCLRHCALL46), `CBL_SEMAPHORE_CLOSE` (HRCLRHCALL47), `CBL_SEMAPHORE_OPEN_INTRA` (HRCLRHCALL48), `CBL_SEMAPHORE_RELEASE` (HRCLRHCALL49), `CBL_SRV_SERVICE_FLAGS_GET` (GUID-EED6B9D2-CFAA-4A93-A589-801C7C293D51), `CBL_SRV_SERVICE_FLAGS_SET` (GUID-0BDFDC65-DCD0-4973-AD46-CD0EAA73516E), `CBL_STRING_CONVERT` (GUID-7334059D-682F-4BC9-87F6-AD81F05A2B88), `CBL_THREAD_CREATE_P` (HRCLRHCALL4J), `CBL_THREAD_LOCK` (HRCLRHCALL4S), `CBL_THREAD_RESUME` (HRCLRHCALL4V), `CBL_THREAD_SLEEP` (HRCLRHCALL4X), `CBL_THREAD_SUSPEND` (HRCLRHCALL4Y), `CBL_THREAD_UNLOCK` (HRCLRHCALL4Z), `CBL_THREAD_YIELD` (HRCLRHCALL51), `CBL_TSTORE_CLOSE` (HRCLRHCALL54), `CBL_TSTORE_CREATE` (HRCLRHCALL55), `CBL_TSTORE_GET` (HRCLRHCALL56), `PC_ISAPI_GET_EXT` (HRCLRHCALL77), `PC_PRINTER_DEFAULT_FONT` (HRCLRHCALL5U), `PC_PRINTER_DEFAULT_NAME` (HRCLRHCALL5V), `PC_PRINTER_DEFAULT_PROPERTIES` (HRCLRHCALL5W), `PC_PRINTER_DRAW_RECTANGLE` (HRCLRHCALL87), `PC_PRINTER_ENUM_CLOSE` (GUID-A39634FA-9F5F-4E27-8CB8-8FFCA6CE42C1), `PC_PRINTER_ENUM_NEXT` (GUID-96E0813D-5CAD-4F26-8984-A1D82B5E8A59), `PC_PRINTER_ENUM_START` (GUID-ED14EC08-66AD-41D6-A8A8-542932C470ED), `PC_PRINTER_GET_BMP_INFO` (HRCLRHCALL89), `PC_PRINTER_GET_COLOR` (HRCLRHCALL5Y), `PC_PRINTER_GET_FONT` (HRCLRHCALL5Z), `PC_PRINTER_INFO_DOTNET` (GUID-D1483EF3-D18A-454E-BC18-BD2343F88E4E), `PC_PRINTER_LINE_FROM_TO` (HRCLRHCALL86), `PC_PRINTER_REDIRECTION_PROC` (HRCLRHCALL63), `PC_PRINTER_SET_BACKGROUND_MIX_MODE` (HRCLRHCALL88), `PC_PRINTER_SET_DEFAULT` (HRCLRHCALL65), `PC_PRINTER_SET_PEN` (HRCLRHCALL84), `PC_PRINTER_SET_POSITION` (HRCLRHCALL85), `PC_WIN_CHAR_TO_OEM` (HRCLRHCALL6B), `PC_WIN_OEM_TO_CHAR` (HRCLRHCALL6D), `PC_WIN_SET_CHARSET` (HRCLRHCALL7P).

By number (uicblr, prcblr, fhdire of Object COBOL 4.1 and 4.1.20): X"84" to X"88" and X"94" to X"97" DOS interrupt, memory and ports; X"91" functions 46 to 49, 52, 53, 69 null and tab insertion, record terminators, scan of a directory; X"A7" functions 16, 17, 18, 25 user attribute, cursor type, console I/O, screen type; X"AF" functions 1, 18, 22, 26 Adis, display character, alarm, get character; X"B0" functions 0, 2, 4 function-key table, shift keys, keyboard interrupts; X"E5" bell; X"F4", X"F5" pack and unpack bytes.

The examples in ~/.cobaltite/patches/examples/micro-focus.tsv name CBL_TOLOWER and CBL_TOUPPER (UOO037).

### PM, 2026-12-29

The list of the missing routines is done: T1020 (told, not silent), T1021 to T1023 (the common ones). This task keeps CBL_ALLOC_MEM and CBL_FREE_MEM and comes after T1020.
