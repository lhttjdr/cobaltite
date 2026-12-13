      *> Message descriptor of MQ, without initial values.
      *> Comes with Cobaltite, for when there is no file of IBM for it.
      *> As in "MQMD" of the Application Programming Reference.
           10 MQMD.
              15 MQMD-STRUCID                  PIC X(4).
              15 MQMD-VERSION                  PIC S9(9) BINARY.
              15 MQMD-REPORT                   PIC S9(9) BINARY.
              15 MQMD-MSGTYPE                  PIC S9(9) BINARY.
              15 MQMD-EXPIRY                   PIC S9(9) BINARY.
              15 MQMD-FEEDBACK                 PIC S9(9) BINARY.
              15 MQMD-ENCODING                 PIC S9(9) BINARY.
              15 MQMD-CODEDCHARSETID           PIC S9(9) BINARY.
              15 MQMD-FORMAT                   PIC X(8).
              15 MQMD-PRIORITY                 PIC S9(9) BINARY.
              15 MQMD-PERSISTENCE              PIC S9(9) BINARY.
              15 MQMD-MSGID                    PIC X(24).
              15 MQMD-CORRELID                 PIC X(24).
              15 MQMD-BACKOUTCOUNT             PIC S9(9) BINARY.
              15 MQMD-REPLYTOQ                 PIC X(48).
              15 MQMD-REPLYTOQMGR              PIC X(48).
              15 MQMD-USERIDENTIFIER           PIC X(12).
              15 MQMD-ACCOUNTINGTOKEN          PIC X(32).
              15 MQMD-APPLIDENTITYDATA         PIC X(32).
              15 MQMD-PUTAPPLTYPE              PIC S9(9) BINARY.
              15 MQMD-PUTAPPLNAME              PIC X(28).
              15 MQMD-PUTDATE                  PIC X(8).
              15 MQMD-PUTTIME                  PIC X(8).
              15 MQMD-APPLORIGINDATA           PIC X(4).
              15 MQMD-GROUPID                  PIC X(24).
              15 MQMD-MSGSEQNUMBER             PIC S9(9) BINARY.
              15 MQMD-OFFSET                   PIC S9(9) BINARY.
              15 MQMD-MSGFLAGS                 PIC S9(9) BINARY.
              15 MQMD-ORIGINALLENGTH           PIC S9(9) BINARY.
