#!/bin/sh
# Downloads the Language References of Micro Focus which the Wayback Machine has, one book
# after another, into reference/micro-focus. Run it from the root of the repository; it can be
# stopped and run again, as what is there is not fetched again. See README.md here.
set -u
T=tools/mf-manuals
r(){ node $T/book.js "$@"; }
r object-cobol-4.1 $T/cdx.txt /documentation/books/oc41books/ /documentation/object-cobol/oc41books/
r net-express-3.0 $T/cdx.txt /documentation/net-express/nx30books/ /documentation/books/nx30books/
r net-express-3.1 $T/cdx.txt /documentation/net-express/nx31books/ /documentation/books/nx31sp1/
r net-express-4.0 $T/cdx.txt /documentation/books/nx40/ /documentation/net-express/nx40/
r server-express-2.0 $T/cdx.txt /documentation/books/sx20books/ /documentation/server-express/sx20books/
r server-express-2.2-sp1 $T/cdx.txt /documentation/books/sx22sp1/
r server-express-4.0 $T/cdx.txt /documentation/books/sx40/ /documentation/server-express/sx40/ /documentation/books/sx40sp1/
r net-express-5.0 $T/cdx.txt /documentation/books/nx50/ /documentation/net-express/nx50/
node $T/dl.js $T/list-see60ux.tsv
r net-express-6.0 $T/cdx.txt /documentation/books/nx60/
r net-express-5.1-ws1 $T/cdx.txt /documentation/books/nx51ws01/ /documentation/net-express/nx51ws01/
r net-express-5.0-ws3 $T/cdx.txt /documentation/books/nx50ws03/
r server-express-5.1 $T/cdx.txt /documentation/books/sx51/ /documentation/server-express/sx51/sx51/ /documentation/books/sx51ws02/ /documentation/server-express/sx51ws02/sx51ws02/
r server-express-6.0 $T/cdx.txt /documentation/books/sx60/
r server-express-4.0-sp2 $T/cdx.txt /documentation/books/sx40sp2/
node $T/dl.js $T/list-ed21.tsv
r server-express-1.0 $T/cdx.txt /documentation/server-express/sx10/books/ /documentation/server-express/sx11/books/
r server-express-2.0.11-sp1 $T/cdx.txt /documentation/books/sx2011sp1/ /documentation/server-express/sx2011sp1/
r object-cobol-4.1.20-unix $T/cdx.txt /documentation/object-cobol/ocu4120/books/ /documentation/object-cobol/ocu42/
r object-cobol-developer-suite-4.1.40 $T/cdx.txt /documentation/books/ocds4140/
r object-cobol-developer-suite-4.2 $T/cdx.txt /documentation/books/ocds42/
r server-express-5.0 $T/cdx.txt /documentation/books/sx50/ /documentation/books/sx50ws03/
r mainframe-express-2.0 $T/cdx.txt /documentation/books/mx20books/
r mainframe-express-2.5-sp1 $T/cdx.txt /documentation/books/mx25sp1/
r mainframe-express-3.0 $T/cdx.txt /documentation/books/mx30/
