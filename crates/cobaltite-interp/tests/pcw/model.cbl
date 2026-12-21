      * A class which inherits from Dependent of dependnt.cbl WITH DATA.
       CLASS-ID. Model DATA IS PROTECTED
               INHERITS FROM Dependent WITH DATA.
       OBJECT SECTION.
       CLASS-CONTROL.
           Model IS CLASS "model"
           Dependent IS CLASS "dependnt".
       OBJECT.
       END OBJECT.
       END CLASS Model.
