<a id="mf-comp-bytes-not-binary"></a>
## Micro Focus: a number of bytes behind COMP when COMP is not binary

Question: what `USAGE COMP (n)` means with `COMP"DISPLAY"`, `COMP"PACKED"`, `COMP"UNPACKED"` (also from `DIALECT"RM"`) or `MS`.

Result: it is an error of the program, COBCH1804, and has no meaning. The number is allowed behind `COMP` only where `COMP` is treated as binary.

- COBCH1804, "A non-BINARY usage should not have a length specifier" (afs1742953264826, Visual COBOL and Enterprise Developer Messages 12.0; GUID-93390CE5-2662-4139-A445-497DB51FBC83, Enterprise Developer 7.0 and 8.0, Visual COBOL 8.0): "A non-BINARY usage data item has been declared with a length specifier. You must remove the length specifier from the declaration."
- Its note: "A length specifier, within the valid parameters of 1 to 16 inclusively, may be permitted on a USAGE COMP item if it is being treated as BINARY usage. This is achieved by explicitly setting the COMP"BINARY" directive, or by using a dialect (such as DIALECT"MF" or DIALECT"ACU") that sets it." 12.0 has `DIALECT"ROCKET"` for `DIALECT"MF"`.
- The same page in Japanese says the same: Enterprise Developer 2.3 Update 2, 3.0, 4.0, 5.0, 10.0 and 11.0, Visual COBOL 2.3 Update 2, 4.0, 5.0 and 11.0.
- `COMP"DISPLAY"`, `COMP"PACKED"` and `COMP"UNPACKED"` each give `COMP` a representation which is not binary; `DIALECT"RM"` sets the last (HRCDRHCDIR1Z, zms1742952256573).
- `MS`: "USAGE IS COMPUTATIONAL means the same as USAGE IS DISPLAY" (HRLHLHDMSO01U906). COBCH1804 does not name `MS`; it applies because DISPLAY is not a BINARY usage.
- HRLHLHPDF40Q agrees: "Integer-1 specifies the number of bytes allocated for a binary (radix-2) data item", and at a group it "applies to each binary data item subordinate to that group".
- RM/COBOL has the same rule: a number behind `COMP` "if the compiler has been configured to treat this usage type as binary" (Language Reference 12, p. 140).
- The limits of the number are COBCH1803, "USAGE BINARY Length specifier cannot be less than 1 or greater than 16" (yam1742953264737, 12.0; GUID-71010DF4-FC54-4667-A89F-7A44A5CAD54E, 7.0 and 8.0), with the examples `BINARY(3)`, valid, and `BINARY(17)`, invalid.

Not told by any page read:

- The severity of COBCH1804.
- `MS` together with `COMP"BINARY"`.
- A group with `COMP (n)` by name: COBCH1804 says "data item".

Searched:

- `reference/micro-focus`, `rm-cobol` and `acucobol`, text pages, for `COMP`, `COMP-4`, `COMP-5` and `COMPUTATIONAL` with a number of one or two digits in parentheses: no example. Those with a number are `BINARY(n)` (GUID-BFFBC04E-A980-4369-947E-2D4CD901EE4E, HRLHLHDRMF01U915). The manuals in PDF were searched for RM/COBOL only.
- The web with WebSearch, no browser, in English, Japanese and Chinese: the page of COBCH1804 in other versions (Visual COBOL 3.0 and 5.0 on microfocus.com), no listing and no result of a run. The forum was not searched, as the page answers the question.
