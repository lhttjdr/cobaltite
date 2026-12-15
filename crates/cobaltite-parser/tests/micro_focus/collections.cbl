*> Statements on lists and dictionaries of JVM COBOL (Visual COBOL 8.0: CREATE GUID-057A5A55,
*> READ GUID-07B98262, WRITE GUID-9F37A708, REWRITE GUID-54161CCB, DELETE GUID-D45B9275,
*> RESET GUID-47BAB18A).
class-id C.
method-id M static.
01 L list[string].
01 D dictionary[string, string].
01 A string.
procedure division.
    create L
    create D
    write L from "x"
    write D from A key "k" invalid key continue not invalid key continue end-write
    read D into A key "k" invalid key continue end-read
    rewrite D from "y" key "k"
    rewrite L from A key 1
    delete D key "k" invalid key continue end-delete
    delete L value A
    reset L
    create D
end method.
end class.
