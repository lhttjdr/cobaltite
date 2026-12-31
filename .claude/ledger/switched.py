"""from switched import refuse: ends a script which writes the ledger, once the PM service rules it (tools/pm/DESIGN.md, 11.5).

The service makes and takes away the file pm/switched; no script has to be changed at that moment, or put back."""
import os
import sys

MARK = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'pm/switched')

def refuse(instead):
    if os.path.exists(MARK):
        print(f'The PM service rules the ledger, and this script writes nothing any more. Use: {instead} (skill pm-service)', file=sys.stderr)
        sys.exit(2)
