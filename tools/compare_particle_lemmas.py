#!/usr/bin/env python3
"""Compare UniDic particle lemma frequencies in the official BCCWJ1 and CEJC lists."""

import argparse
import csv
from collections import Counter, defaultdict
from io import TextIOWrapper
from pathlib import Path
from zipfile import ZipFile


def read_counts(archive, filename, lemma_field, pos_field):
    counts = Counter()
    parts = defaultdict(set)
    total = 0
    with ZipFile(archive) as data:
        name, = (n for n in data.namelist() if n.rsplit("/", 1)[-1] == filename)
        with data.open(name) as stream, TextIOWrapper(stream, encoding="utf-8-sig") as tsv:
            for row in csv.DictReader(tsv, delimiter="\t"):
                frequency = int(row["frequency"])
                total += frequency
                pos = row[pos_field]
                if pos.startswith("助詞-"):
                    lemma = row[lemma_field]
                    counts[lemma] += frequency
                    parts[lemma].add(pos.removeprefix("助詞-"))
    return counts, parts, total


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bccwj", type=Path, help="BCCWJ1 short-unit frequency ZIP v1.1")
    parser.add_argument("cejc", type=Path, help="CEJC short-unit lemma/word-form ZIP v202209")
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    written, wpos, nw = read_counts(
        args.bccwj, "BCCWJ_frequencylist_suw_ver1_1.tsv", "lemma", "pos"
    )
    spoken, spos, ns = read_counts(
        args.cejc, "2_cejc_frequencylist_suw_token.tsv", "語彙素", "品詞"
    )
    lemmas = sorted(written.keys() | spoken.keys(), key=lambda x: (-written[x], -spoken[x], x))
    with args.output.open("w", encoding="utf-8", newline="") as output:
        writer = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow(["lemma", "bccwj_pos", "bccwj_count", "bccwj_per_million",
                         "cejc_pos", "cejc_count", "cejc_per_million"])
        for lemma in lemmas:
            writer.writerow([
                lemma, " ".join(sorted(wpos[lemma])), written[lemma],
                f"{written[lemma] * 1_000_000 / nw:.1f}",
                " ".join(sorted(spos[lemma])), spoken[lemma],
                f"{spoken[lemma] * 1_000_000 / ns:.1f}",
            ])
    print(f"BCCWJ: {len(written)} particle lemmas, {sum(written.values())}/{nw} words")
    print(f"CEJC: {len(spoken)} particle lemmas, {sum(spoken.values())}/{ns} words")
    print(f"Union: {len(lemmas)} lemmas")


if __name__ == "__main__":
    main()
