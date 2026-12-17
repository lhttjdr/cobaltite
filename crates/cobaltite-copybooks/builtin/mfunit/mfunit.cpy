      *> The constants of the Micro Focus Unit Testing Framework for the
      *> names of the entry points of a test fixture and of its routines.
      *> Comes with Cobaltite, for when the file of Micro Focus is not
      *> there. Written after the pages of Visual COBOL 11.0: the entry
      *> point names of GUID-E6B7EBE0 and GUID-12A1EE74, the routines of
      *> GUID-4F11D926, GUID-E42A30E9 and GUID-232346CA, and the return
      *> code of a test which passed, 0 (GUID-338FFB06, GUID-3F646409).
      *> MFU-FAIL-RETURN-CODE and the fields of the metadata are not here,
      *> as no page tells their values and sizes.
       78  MFU-TC-PREFIX                  VALUE "MFUT_".
       78  MFU-TC-SETUP-PREFIX            VALUE "MFUS_".
       78  MFU-TC-TEARDOWN-PREFIX         VALUE "MFUE_".
       78  MFU-TC-METADATA-SETUP-PREFIX   VALUE "MFUM_".
       78  MFU-TC-SETUP-DD-PREFIX         VALUE "MFUDS_".
       78  MFU-TC-TEARDOWN-DD-PREFIX      VALUE "MFUDE_".
       78  MFU-GLOBAL-METADATA-PREFIX     VALUE "MFUGM_".
       78  MFU-GLOBAL-COMMANDLINE-PREFIX  VALUE "MFUGA_".
       78  MFU-ASSERT-FAIL                VALUE "MFU_ASSERT_FAIL".
       78  MFU-ASSERT-FAIL-Z              VALUE "MFU_ASSERT_FAIL_Z".
       78  MFU-GET-FILE                   VALUE "MFU_GET_FILE".
       78  MFU-PASS-RETURN-CODE           VALUE 0.
