# Delivery 309: notes for the docs check

- T1156: design/shared-storage.md:339 cites 3021-3-605-60 pp. 412 and 424; the reference to the standard is on p. 413 only. docs/evidence/README.md#subscripts-of-set: add the Hitachi books searched with the chain 3021-3-602-50 p. 117, 3021-3-605-60 p. 455, X3.23-1985 VI-128 (design-reviewer's text in gates.tsv).
- T1125: docs/using/calls.md (en, zh, ja) on E(5 / J): compiled GnuCOBOL ADD leaves it to the runtime (CHK-057); needs a run (COMPUTE, signed and binary receivers, IBM) before the sentence is narrowed.
- T1207 (when it is in a batch): cargo test -p cobaltite-cli --features mq --test mq_mode belongs to the full test.
