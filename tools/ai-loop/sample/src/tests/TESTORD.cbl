      $set case
000100 program-id. TESTORD.
000110 data division.
000120 working-storage section.
000130 copy "mfunit.cpy".
000140 copy ORDHEAD.
000150 copy ORDLINE.
000160 copy LKAREA.
000170 procedure division.
000180 goback.
000190 entry MFU-TC-PREFIX & "ValidOrder".
000200     initialize ord-header ord-lines
000210     move "ORD90001" to ord-id
000220     move "C00001" to ord-cust-id
000230     move "CA" to ord-state
000240     move "G" to ord-class
000250     move "BK0001" to line-item(1)
000260     move 3 to line-qty(1)
000270     move 25.00 to line-price(1)
000280     move "ST0002" to line-item(2)
000290     move 2 to line-qty(2)
000300     move 4.50 to line-price(2)
000310     call "ORD002" using ord-header ord-lines lk-reason
000320     if lk-reason not = "0000"
000330     call MFU-ASSERT-FAIL-Z using
000340     by reference z"a valid order was rejected"
000350     goback returning 1
000360     end-if
000370     goback returning MFU-PASS-RETURN-CODE.
000380 entry MFU-TC-PREFIX & "UnknownState".
000390     initialize ord-header ord-lines
000400     move "ORD90002" to ord-id
000410     move "C00001" to ord-cust-id
000420     move "ZZ" to ord-state
000430     move "G" to ord-class
000440     move "BK0001" to line-item(1)
000450     move 1 to line-qty(1)
000460     move 25.00 to line-price(1)
000470     move "ST0002" to line-item(2)
000480     move 1 to line-qty(2)
000490     move 4.50 to line-price(2)
000500     call "ORD002" using ord-header ord-lines lk-reason
000510     if lk-reason not = "E004"
000520     call MFU-ASSERT-FAIL-Z using
000530     by reference z"the state ZZ is not served"
000540     goback returning 1
000550     end-if
000560     goback returning MFU-PASS-RETURN-CODE.
000570 entry MFU-TC-PREFIX & "PricedWithPromo".
000580     initialize ord-header ord-lines
000590     move "ORD90003" to ord-id
000600     move "BK" to line-category(1)
000610     move 3 to line-qty(1)
000620     move 25.00 to line-price(1)
000630     move "ST" to line-category(2)
000640     move 2 to line-qty(2)
000650     move 4.50 to line-price(2)
000660     call "ORD003" using ord-header ord-lines lk-result
000670     if line-amount(1) not = 50.00
000680     call MFU-ASSERT-FAIL-Z using
000690     by reference z"three books for the price of two"
000700     goback returning 1
000710     end-if
000720     if line-amount(2) not = 9.00
000730     call MFU-ASSERT-FAIL-Z using
000740     by reference z"line two"
000750     goback returning 1
000760     end-if
000770     goback returning MFU-PASS-RETURN-CODE.
000780 end program TESTORD.
