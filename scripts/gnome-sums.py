#!/usr/bin/env python3
"""Read the sums GNOME's calculator is tested with from a copy of its source.

    git clone --depth 1 https://gitlab.gnome.org/GNOME/gnome-calculator.git
    scripts/gnome-sums.py gnome-calculator > sums.tsv
    GNOME_SUMS=$PWD/sums.tsv cargo test -p breadcalc-engine
"""

import pathlib
import re
import sys

TEXT = r'"((?:[^"\\]|\\.)*)"'


def plain(text):
    return text.replace('\\"', '"').replace("\\\\", "\\")


source = pathlib.Path(sys.argv[1], "tests/test-equation.vala")
for line in source.read_text().splitlines():
    line = line.strip()
    if line.startswith("//"):
        continue
    if found := re.match(r"(number_base|wordlen)\s*=\s*(\w+);", line):
        print(found[1], found[2], "", sep="\t")
    if found := re.match(r"angle_units = AngleUnit\.(\w+);", line):
        print("angle", found[1], "", sep="\t")
    for found in re.finditer(rf"test \({TEXT},\s*{TEXT},\s*([\w.]+)\)", line):
        wanted = plain(found[2]) if found[3] == "0" else "ERROR"
        print("test", plain(found[1]), wanted, sep="\t")
