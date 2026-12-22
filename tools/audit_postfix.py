"""Find unchanged and order-independent results in the checked Japanese fixtures."""

import csv
from itertools import combinations
from pathlib import Path
import sys

DATA = Path(__file__).resolve().parents[1] / "tests" / "data"


def table(name):
    with (DATA / name).open(encoding="utf-8") as source:
        return list(csv.reader(source, delimiter="\t"))


def following(text, endings):
    for index in range(len(text)):
        if (tails := endings.get(text[index:])) is not None:
            return [text[:index] + tail for tail in tails]
    raise ValueError(f"No Japanese paradigm for {text}")


def audit(output):
    header, *pairs = table("postfix-ja.tsv")
    columns = header[2:]
    title, *rows = table("postfix-ja-next.tsv")
    assert title[1:] == columns
    endings = {key: tails for key, *tails in rows}
    for key, base, *middle in pairs:
        assert len(middle) == len(columns)
        for modifier, result in zip(columns, middle, strict=True):
            if result == base:
                output.writerow(["unchanged", key, base, modifier, "", result])
        if base.endswith(("。", "、")):
            continue
        grid = [following(text, endings) for text in middle]
        for i, results in enumerate(grid):
            for modifier, result in zip(columns, results, strict=True):
                if result == middle[i]:
                    output.writerow(["unchanged", key, base, columns[i], modifier, result])
        # Count each distinct pair only once. Matching readings are review
        # candidates, including intentional ones such as polite invitations.
        for i, j in combinations(range(len(columns)), 2):
            if grid[i][j] == grid[j][i]:
                output.writerow(["same_when_reversed", key, base, columns[i], columns[j], grid[i][j]])


if __name__ == "__main__":
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(["kind", "stroke", "reading", "first", "second", "result"])
    audit(writer)
