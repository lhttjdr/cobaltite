       rd :L:-list control is final.
       01 :L:-sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 :L:-total type control footing final line plus 1.
          03 column 1  pic x(6) value "total".
          03 :L:-sold column 8 pic zzz9
             sum amount upon :L:-sale.
