       identification division.
       program-id. regions.
       environment division.
       input-output section.
       file-control.
           select north-file assign to "north.txt"
               organization line sequential.
           select south-file assign to "south.txt"
               organization line sequential.
       data division.
       file section.
       fd north-file report is north-list.
       fd south-file report is south-list.
       working-storage section.
       01 amount       pic 9(4) value 100.
       01 shown        pic zzz9.
       report section.
       copy "list2.cpy" replacing ==:L:== by ==north==.
       copy "list2.cpy" replacing ==:L:== by ==south==.
       procedure division.
       declaratives.
       last-line section.
           use before reporting south-total.
       show-it.
           move south-sold to shown
           display "south:" shown.
       end declaratives.
       main section.
       start-it.
           open output north-file south-file
           initiate north-list south-list
           generate north-sale
           move 250 to amount
           generate south-sale
           generate south-sale
           terminate north-list south-list
           close north-file south-file
           goback.
