# Suppressed values of alternate keys (Micro Focus)

What `SUPPRESS` of `ALTERNATE RECORD KEY` does, and why a program which has it can stop with `UFI057` or `UFI058`.

Related: [the points](../unspecified-behaviour.md) · [indexed files and their keys](indexed-files.md) · [all docs](../README.md)

**A record whose alternate key has only the suppressed character is stored, but is not in the index of that key (fhmisc).** `run`, compiled programs and Java do the same.

- `WRITE` stores the record, and `READ` by the record key finds it.
- `WRITE` and `REWRITE` give 00, not 02, where another record has the suppressed value too: no duplicate is in the index.
- `READ` and `START` with `=` by the suppressed value find nothing: `INVALID KEY`, status 23.
- `READ NEXT` and `READ PREVIOUS` by the alternate key pass over these records.
- `REWRITE` to the suppressed value takes the record out of the index, `REWRITE` from it puts it in.
- A key which has the character only in some positions is in the index.

The first rule is that of the manual. The others follow from it; no page writes them out.

## What stops a program

| Program | What happens | What to do |
| --- | --- | --- |
| Suppresses a value of different characters, such as `ALL "AB"`, or has a key with DBCS characters | refused before it runs, at every level: `UFI057` | Use one character. Repeated over the whole key, as `ALL "AA"`, it is one too |
| Has no `DUPLICATES` for the key | refused before it runs, at every level: `UFI058` | Write `WITH DUPLICATES`, if two records may have the same value |
| Has `SUPPRESS` for `RECORD KEY` | refused before it runs | Leave it out: only alternate keys can be sparse |

`SUPPRESS` is part of the key. A program without it which opens a file made with it gets 39, and the other way too. The first line of such a file is `cobaltite indexed file 3`, and older versions of Cobaltite refuse it.

Older versions of Cobaltite refused every program with `SUPPRESS`, so no program which ran before does something else.

## Example

```cobol
       identification division.
       program-id. sparse.
       environment division.
       input-output section.
       file-control.
           select customers assign to "f.dat"
             organization is indexed access is dynamic
             record key is c-number
             alternate record key is c-phone
               with duplicates suppress when spaces
             file status is c-status.
       data division.
       file section.
       fd customers.
       01 customer.
          03 c-number   pic x(2).
          03 c-phone    pic x(4).
       working-storage section.
       01 c-status      pic xx.
       procedure division.
       main-paragraph.
           open output customers
           move "01" to c-number move spaces to c-phone
           write customer
           move "02" to c-number move "5511" to c-phone
           write customer
           move "03" to c-number move spaces to c-phone
           write customer
           close customers
           open input customers
           move low-values to c-phone
           start customers key is > c-phone
           perform until c-status = "10"
             read customers next record
               not at end display c-number
             end-read
           end-perform
           move spaces to c-phone
           read customers key is c-phone
             invalid key display c-status
           end-read
           move "01" to c-number
           read customers key is c-number
             not invalid key display c-number
           end-read
           close customers
           goback.
```

Two customers have no telephone number. The run shows the only one in the index of `c-phone`, the status of the `READ` by spaces, and the first customer, found by its number:

```sh
cobaltite run --dialect MF sparse.cbl
```

```text
02
23
01
```
