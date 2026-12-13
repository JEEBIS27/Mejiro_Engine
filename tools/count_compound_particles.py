#!/usr/bin/env python3
"""Count multi-token particle long units annotated in Japanese GSD CoNLL-U."""

import argparse
import csv
from collections import Counter
from pathlib import Path

from count_particle_sequences import sentences


def count_sentence(sentence, occurrences, before_comma):
    starts = []
    for index, token in enumerate(sentence):
        label = token.misc["LUWBILabel"]
        if label == "B":
            starts.append(index)
        elif label != "I" or not starts:
            raise ValueError(f"Unexpected long-unit boundary at {token.form!r}: {label!r}")

    for start, end in zip(starts, starts[1:] + [len(sentence)]):
        pos = sentence[start].misc["LUWPOS"]
        if end - start < 2 or not pos.startswith("助詞-"):
            continue
        if not all(token.joins_next for token in sentence[start:end - 1]):
            continue
        forms = tuple(token.form for token in sentence[start:end])
        key = (forms, pos)
        occurrences[key] += 1
        if end < len(sentence) and sentence[end - 1].joins_next and sentence[end].form == "、":
            before_comma[key] += 1


def count_surface_matches(sentence, surfaces, prefixes, matches):
    """Also count matching spellings across other long-unit boundaries."""
    for start, token in enumerate(sentence):
        text = token.form
        end = start
        while text in prefixes:
            if text in surfaces:
                matches[text] += 1
            if not sentence[end].joins_next or end + 1 == len(sentence):
                break
            end += 1
            text += sentence[end].form


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inputs", type=Path, nargs="+", help="Japanese GSD short-unit CoNLL-U files")
    parser.add_argument("--output", required=True, type=Path, help="UTF-8 TSV")
    args = parser.parse_args()
    occurrences = Counter()
    before_comma = Counter()
    for path in args.inputs:
        for sentence in sentences(path):
            count_sentence(sentence, occurrences, before_comma)

    surfaces = {"".join(forms) for forms, _ in occurrences}
    prefixes = {form[:end] for form in surfaces for end in range(1, len(form) + 1)}
    matches = Counter()
    for path in args.inputs:
        for sentence in sentences(path):
            count_surface_matches(sentence, surfaces, prefixes, matches)

    with args.output.open("w", encoding="utf-8", newline="") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(["units", "surface", "components", "luw_pos", "occurrences",
                         "before_comma", "surface_occurrences"])
        for (forms, pos), count in sorted(occurrences.items(), key=lambda item: (-item[1], item[0])):
            surface = "".join(forms)
            writer.writerow([len(forms), surface, " ".join(forms), pos, count,
                             before_comma[forms, pos], matches[surface]])


if __name__ == "__main__":
    main()
