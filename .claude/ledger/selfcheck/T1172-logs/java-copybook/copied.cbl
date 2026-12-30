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
       copy "list.cpy" replacing ==:L:== by ==north==.
       copy "list.cpy" replacing ==:L:== by ==south==.
       procedure division.
       declaratives.
       last-line section.
           use before reporting total of south-list.
       show-it.
           move sold of south-list to shown
           display "south:" shown.
       end declaratives.
       main section.
       start-it.
           open output north-file south-file
           initiate north-list south-list
           generate sale of north-list
           move 250 to amount
           generate sale of south-list
           generate sale of south-list
           terminate north-list south-list
           close north-file south-file
           goback.
