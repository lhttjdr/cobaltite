      * Data names with # in JSON and XML of Micro Focus: it is not
      * part of the name (AseJ0ppO6JrB4gBS5rE5FA of Visual COBOL 11.0,
      * c5hUvFM3~REdTprn24lLIg, Su1UnFQnEH6nn8hS27gU_Q), but in a name
      * which NAME gives.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMESMF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 #Msg.
          05 #Pid PIC 9(4) VALUE 12.
          05 ##Two PIC X VALUE 'k'.
          05 #Row PIC 9 OCCURS 2.
          05 #1st PIC 9 VALUE 7.
       01 D PIC X(200).
       01 I PIC 9(5).
       01 J PIC 9(5).
       PROCEDURE DIVISION.
       MAIN.
           MOVE 3 TO #Row(1)
           MOVE 4 TO #Row(2)
           JSON GENERATE D FROM #Msg COUNT I
           DISPLAY D(1:I)
           JSON GENERATE D FROM #Msg COUNT I NAME OF #Pid IS '#Pid'
           DISPLAY D(1:I)
           XML GENERATE D FROM #Msg COUNT I NAME OF ##Two IS 'Two'
           DISPLAY D(1:I)
           MOVE '{"msg":{"PID":1289,"#two":"x","row":[1,2],"1st":8}}'
             TO D
           JSON PARSE D INTO #Msg END-JSON
           MOVE JSON-CODE TO I
           MOVE JSON-STATUS TO J
           DISPLAY I ' ' J ' ' #Pid ##Two #Row(1) #Row(2)
             #1st
           STOP RUN.
