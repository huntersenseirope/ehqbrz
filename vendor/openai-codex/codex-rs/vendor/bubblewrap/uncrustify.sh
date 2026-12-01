#!/bin/sh
# 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
uncrustify -c uncrustify.cfg --no-backup `git ls-tree --name-only -r HEAD | grep \\\.[ch]$`
