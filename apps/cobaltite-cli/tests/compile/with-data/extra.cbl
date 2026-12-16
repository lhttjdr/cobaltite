       CLASS-ID. Extra EXTEND Account WITH DATA.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Extra IS CLASS "extra".
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       METHOD-ID. "peek".
       PROCEDURE DIVISION.
           DISPLAY "peek " Item
           EXIT METHOD.
       END METHOD "peek".
       END OBJECT.
       END CLASS Extra.
