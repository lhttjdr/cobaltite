      $set case
000100 program-id. TESTMATH.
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
000280 entry MFU-TC-PREFIX & "GoldDiscount".
000290     move "G" to ws-class
000300     move 200.00 to ws-subtotal
000310     call "UTIL001" using ws-class ws-subtotal ws-discount
000320     if ws-discount not = 20.00
000330     call MFU-ASSERT-FAIL-Z using
000340     by reference z"gold discount of 200.00"
000350     goback returning 1
000360     end-if
000370     goback returning MFU-PASS-RETURN-CODE.
000380 entry MFU-TC-PREFIX & "StandardNoDiscount".
000390     move "N" to ws-class
000400     move 150.00 to ws-subtotal
000410     call "UTIL001" using ws-class ws-subtotal ws-discount
000420     if ws-discount not = 0
000430     call MFU-ASSERT-FAIL-Z using
000440     by reference z"standard has no discount"
000450     goback returning 1
000460     end-if
000470     goback returning MFU-PASS-RETURN-CODE.
000480 entry MFU-TC-PREFIX & "CaliforniaTax".
000490     move "CA" to ws-state
000500     move 100.00 to ws-taxable
000510     call "UTIL002" using ws-state ws-taxable ws-tax
000520     if ws-tax not = 7.00
000530     call MFU-ASSERT-FAIL-Z using
000540     by reference z"tax of California"
000550     goback returning 1
000560     end-if
000570     goback returning MFU-PASS-RETURN-CODE.
000580 entry MFU-TC-PREFIX & "OtherStateTax".
000590     move "OR" to ws-state
000600     move 100.00 to ws-taxable
000610     call "UTIL002" using ws-state ws-taxable ws-tax
000620     if ws-tax not = 5.00
000630     call MFU-ASSERT-FAIL-Z using
000640     by reference z"tax of another state"
000650     goback returning 1
000660     end-if
000670     goback returning MFU-PASS-RETURN-CODE.
000680 end program TESTMATH.
