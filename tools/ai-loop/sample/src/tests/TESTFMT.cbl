      $set case
000100 program-id. TESTFMT.
000110 data division.
000120 working-storage section.
000130 copy "mfunit.cpy".
000140 01  ws-amount         pic s9(7)v99 comp-3 value 0.
000150 01  ws-text           pic x(16).
000160 01  ws-code           pic x(4).
000170 01  ws-msg            pic x(40).
000180 01  ws-class          pic x(1).
000190 01  ws-subtotal       pic s9(7)v99 comp-3 value 0.
000200 01  ws-discount       pic s9(7)v99 comp-3 value 0.
000210 01  ws-state          pic x(2).
000220 01  ws-taxable        pic s9(7)v99 comp-3 value 0.
000230 01  ws-tax            pic s9(7)v99 comp-3 value 0.
000240 01  ws-ident          pic x(6).
000250 01  ws-digit          pic 9.
000260 procedure division.
000270 goback.
000280 entry MFU-TC-PREFIX & "MoneyText".
000290     move 1234.56 to ws-amount
000300     call "UTIL003" using ws-amount ws-text
000310     if ws-text not = "     $1,234.56"
000320     call MFU-ASSERT-FAIL-Z using
000330     by reference z"money text"
000340     goback returning 1
000350     end-if
000360     goback returning MFU-PASS-RETURN-CODE.
000370 entry MFU-TC-PREFIX & "MessageOfCode".
000380     move "E001" to ws-code
000390     call "UTIL004" using ws-code ws-msg
000400     if ws-msg(1:18) not = "CUSTOMER NOT FOUND"
000410     call MFU-ASSERT-FAIL-Z using
000420     by reference z"message of E001"
000430     goback returning 1
000440     end-if
000450     goback returning MFU-PASS-RETURN-CODE.
000460 entry MFU-TC-PREFIX & "CheckDigit".
000470     move "C00001" to ws-ident
000480     call "UTIL005" using ws-ident ws-digit
000490     if ws-digit not = 9
000500     call MFU-ASSERT-FAIL-Z using
000510     by reference z"check digit of C00001"
000520     goback returning 1
000530     end-if
000540     goback returning MFU-PASS-RETURN-CODE.
000550 end program TESTFMT.
