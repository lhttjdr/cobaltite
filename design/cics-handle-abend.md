# HANDLE ABEND of EXEC CICS

Cases: [cases/cics-handle-abend.tsv](cases/cics-handle-abend.tsv). What a user sees: [cics.md](../docs/execution/cics.md), and the [guide](../docs/using/input/README.md#cics).

## Purpose and limits

Which exit gets an abend, and when an exit is active. The other commands of HANDLE have the same places (`Handling`), but no cases here yet. Java does not translate `EXEC CICS`.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-description/src/cics/exec/control.rs`: `Control::handle`, `Control::exit_for` | What the command changes; the exit which an abend goes to | run, compiled |
| `crates/cobaltite-description/src/cics/exec.rs`: `State::entered_exit` | The exit of a level which its exit program took over | run, compiled |
| `crates/cobaltite-interp/src/cics.rs`: `abends` | Leaves the programs up to the exit, or starts the level again with the program | run |
| `crates/cobaltite-native/src/cics.rs`: `abends` | The same with `Unwinding`; `next_in_level` starts the level again | compiled |

## Data and states

`Handling::exit` of a program is an exit and whether it is active.

| Event | Exit | Active |
| --- | --- | --- |
| `LABEL`, `PROGRAM` | the new one | yes |
| `CANCEL`, or no option | stays | no |
| an abend goes there, `LABEL` | stays | no |
| an abend goes there, `PROGRAM` | stays, as the exit of the level which starts again with the program | no |
| `XCTL` | none | |
| `RESET` | stays | yes, if there is one |
| `PUSH HANDLE`, `POP HANDLE` | none; that of before | as before |

## Steps

1. `ABEND CANCEL` ends the task.
2. The active exit of the program gets the abend; else that of the program which started its level by `LINK`, and so on upwards.
3. The exit becomes inactive before it runs.
4. A `PROGRAM` takes the place of all programs of the level. What they said by `HANDLE` is dropped, and `State::entered_exit` puts the exit back, inactive, so that `RESET` in it finds it. The compiled program does so only in `next_in_level`: when the program of a level comes back, what it said is dropped.

## Decisions

- An inactive exit is kept, as `RESET` reactivates "an exit canceled by a HANDLE ABEND CANCEL command, or by CICS" (SC34-7402-00, p. 315).
- Where a contained program abends, only an active exit of a program around it counts as one: not one which was canceled, nor one to which an abend went.
- `RESET` in the exit program reactivates the exit for the level, as "CICS deactivates the exit upon entry to the exit routine or program" and `RESET` is for "the logical level of the issuing program" (SC34-7401-00, p. 372).
- A program which says `RESET` and abends each time runs without end, as nothing in the pages ends it.

## Refusals

- `HANDLE ABEND LABEL` without a label, and a `PROGRAM` which is not among the sources: at the command and at the abend.
- An abend in a contained program while the exit of a program around it is active: at the abend.

## Known limits

- The exit of a program around a contained one is not yet reached: the programs in between would have to be left within one level.
