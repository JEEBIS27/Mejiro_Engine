#!/usr/bin/env python3
"""Count adjacent UniDic particle forms in Japanese short-unit CoNLL-U files."""

import argparse
import csv
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path


@dataclass
class Token:
    form: str
    xpos: str
    misc: dict[str, str]

    @property
    def joins_next(self):
        return self.misc.get("SpaceAfter") == "No"


def sentences(path):
    sentence = []
    with path.open(encoding="utf-8") as source:
        for line in source:
            if line.startswith("#"):
                continue
            if not line.strip():
                if sentence:
                    yield sentence
                    sentence = []
                continue
            fields = line.rstrip("\n").split("\t")
            if not fields[0].isdigit():
                continue  # CoNLL-U range or empty node
            misc = dict(item.split("=", 1) for item in fields[9].split("|") if "=" in item)
            sentence.append(Token(fields[1], fields[4], misc))
    if sentence:
        yield sentence


@dataclass
class Counts:
    occurrences: int = 0
    before_comma: int = 0
    maximal: int = 0
    maximal_before_comma: int = 0


def count_run(forms, before_comma, counts):
    for start in range(len(forms)):
        for end in range(start + 1, len(forms) + 1):
            row = counts[tuple(forms[start:end])]
            row.occurrences += 1
            ends_run = end == len(forms)
            if ends_run and before_comma:
                row.before_comma += 1
            if start == 0 and ends_run:
                row.maximal += 1
                row.maximal_before_comma += int(before_comma)


def count_sentence(sentence, counts, xpos_counts, pairs, pair_commas):
    run = []
    for i, token in enumerate(sentence):
        following = sentence[i + 1] if token.joins_next and i + 1 < len(sentence) else None
        if following is not None:
            pair = (token.form, following.form)
            if pair in pairs:
                coarse_pos = (token.xpos.partition("-")[0], following.xpos.partition("-")[0])
                pairs[pair][coarse_pos] += 1
                if following.joins_next and i + 2 < len(sentence) and sentence[i + 2].form == "、":
                    pair_commas[pair] += 1
        if not token.xpos.startswith("助詞-"):
            continue
        run.append(token.form)
        xpos_counts[token.form][token.xpos] += 1
        if following is None or not following.xpos.startswith("助詞-"):
            count_run(run, following is not None and following.form == "、", counts)
            run = []


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inputs", type=Path, nargs="+", help="Japanese SUW CoNLL-U file(s)")
    parser.add_argument("--output", required=True, type=Path, help="UTF-8 TSV")
    parser.add_argument("--pair", nargs=2, action="append", default=[], metavar=("LEFT", "RIGHT"),
                        help="also print POS counts for an adjacent surface pair (repeatable)")
    args = parser.parse_args()
    counts = defaultdict(Counts)
    xpos_counts = defaultdict(Counter)
    pairs = {tuple(pair): Counter() for pair in args.pair}
    pair_commas = Counter()
    sentence_count = token_count = comma_count = 0
    for path in args.inputs:
        for sentence in sentences(path):
            sentence_count += 1
            token_count += len(sentence)
            comma_count += sum(token.form == "、" for token in sentence)
            count_sentence(sentence, counts, xpos_counts, pairs, pair_commas)

    rows = sorted(counts.items(), key=lambda item: (len(item[0]), -item[1].occurrences, item[0]))
    with args.output.open("w", newline="", encoding="utf-8") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(["units", "surface", "components", "occurrences", "before_comma",
                         "maximal", "maximal_before_comma", "unigram_xpos_counts"])
        for forms, row in rows:
            pos = "-"
            if len(forms) == 1:
                pos = " ".join(f"{tag}={n}" for tag, n in sorted(xpos_counts[forms[0]].items()))
            writer.writerow([len(forms), "".join(forms), " ".join(forms), row.occurrences,
                             row.before_comma, row.maximal, row.maximal_before_comma, pos])

    print(f"sentences={sentence_count} tokens={token_count} commas={comma_count}")
    print(f"particle_tokens={sum(row.occurrences for forms, row in rows if len(forms) == 1)} "
          f"maximal_runs={sum(row.maximal for _, row in rows)} "
          f"runs_before_comma={sum(row.maximal_before_comma for _, row in rows)}")
    for pair, frequencies in pairs.items():
        breakdown = " ".join(f"{a}+{b}={n}" for (a, b), n in sorted(frequencies.items()))
        print(f"{'+'.join(pair)} {sum(frequencies.values())} before_comma={pair_commas[pair]} {breakdown}".rstrip())


if __name__ == "__main__":
    main()
