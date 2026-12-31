$set defaultcalls"1024"
identification division.
program-id. M.
environment division.
configuration section.
special-names.
    call-convention 0 is std.
data division.
working-storage section.
01 a pic x value x"41".
01 b pic x value x"20".
01 n pic x(10) value "CBL_OR".
procedure division.
call std "CBL_OR" using a b by value 1
display b
move x"20" to b
call std n using a b by value 1
display b
stop run.
