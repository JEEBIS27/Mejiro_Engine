#!/usr/bin/env python3
"""Extract readable, regular verb pairs from NINJAL's Compound Verb Lexicon."""

import argparse
import re
import xml.etree.ElementTree as ET
from pathlib import Path
from zipfile import ZipFile

NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
KANA = re.compile(r"[ぁ-ゖ]+")


def extract_pairs(source):
    with ZipFile(source) as workbook:
        shared = ET.fromstring(workbook.read("xl/sharedStrings.xml"))
        sheet = ET.fromstring(workbook.read("xl/worksheets/sheet1.xml"))

    strings = [
        "".join(text.text or "" for text in value.findall(".//m:t", NS))
        for value in shared.findall("m:si", NS)
    ]
    rows = sheet.findall("m:sheetData/m:row", NS)

    def relevant_cells(row):
        cells = {}
        for cell in row:
            column = cell.attrib["r"].rstrip("0123456789")
            if column not in {"D", "J", "M"}:
                continue
            value = cell.findtext("m:v", namespaces=NS)
            if value is not None:
                cells[column] = strings[int(value)] if cell.get("t") == "s" else value
        return cells

    header = relevant_cells(rows[0])
    if not all(text in header.get(column, "") for column, text in [
        ("D", "よみ"), ("J", "連用形"), ("M", "後項よみ"),
    ]):
        raise ValueError("unexpected Compound Verb Lexicon columns")

    pairs = set()
    for row in rows[1:]:
        cells = relevant_cells(row)
        first = cells.get("J", "").strip()
        second = cells.get("M", "").strip()
        # This lookup can concatenate regular readings. It cannot generate a
        # changed pronunciation, or afford to match a row without both verbs.
        if (
            KANA.fullmatch(first)
            and KANA.fullmatch(second)
            and cells.get("D", "").strip() == first + second
        ):
            pairs.add((first, second))
    return sorted(pairs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workbook", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    pairs = extract_pairs(args.workbook)
    args.output.write_text("".join(f"{first}\t{second}\n" for first, second in pairs), encoding="utf-8")
    print(f"{len(pairs)} compound pairs")


if __name__ == "__main__":
    main()
