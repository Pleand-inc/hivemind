#!/bin/sh
[ "$#" = 0 ] && exit
here=${0%/*}
echo $$ >> "$here/starts"
. "$here/manner"
