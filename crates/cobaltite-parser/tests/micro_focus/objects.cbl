CLASS-ID. C1 IS EXTERNAL.
END CLASS C1.
CLASS-ID. C2 DATA IS PRIVATE.
END CLASS C2.
CLASS-ID. C3 DATA IS RESTRICTED.
END CLASS C3.
CLASS-ID. C4 EXTEND BASE WITH DATA.
END CLASS C4.
class-id C.
working-storage section.
01 ChangeEvent type MyDelegate event public.
01 K constant value 5.
01 L is constant value 6.
class-id Nested2 sharing parent.
end class.
method-id M.
local-storage section.
01 O object.
01 O2 object.
01 D type MyDelegate.
procedure division.
    move O as C to O2
    set O2 to O as C only
    set O2 to O as factory of C
    set O2 to O as universal
    if O as C = O2 continue end-if
    set d to d + method type C::M1
    set d to method type C::M1 + d
    set d to d - method C::M3
end method.
end class.
