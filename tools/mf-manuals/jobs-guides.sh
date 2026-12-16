#!/bin/sh
# Downloads the File Handling books (fh), and where there are, the Programmer's Guides to
# Writing Programs (pr) and the Error Messages (em), into the folders of the Language
# References. Run it from the root of the repository; see README.md here.
set -u
T=$(dirname "$0")
r(){ MF_BOOKS="$1" node $T/book.js "$2" $T/cdx-guides.txt "$3" ${4:-}; }
# The pictures of the Language Reference which were not fetched yet.
node $T/book.js server-express-2.0 $T/cdx.txt /documentation/books/sx20books/ /documentation/server-express/sx20books/
r 'pr|fh|em' server-express-2.0 /documentation/server-express/sx20books/
r 'pr|fh|em' object-cobol-4.1 /documentation/object-cobol/oc41books/
r 'pr|fh|em' object-cobol-4.1.20-unix /documentation/object-cobol/ocu4120/books/
r 'fh' net-express-3.1 /documentation/net-express/nx31books/
r 'fh' net-express-3.0 /documentation/net-express/nx30books/
r 'pr|fh|em' server-express-1.0 /documentation/server-express/sx10/books/
