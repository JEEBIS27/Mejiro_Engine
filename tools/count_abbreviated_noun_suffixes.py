#!/usr/bin/env python3
"""Measure what follows nouns available as built-in Mejiro abbreviations."""

import argparse
import csv
import re
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path
from typing import NamedTuple
from xml.etree.ElementTree import iterparse
from zipfile import ZipFile

from count_particle_sequences import sentences

KANA = str.maketrans({chr(c): chr(c - 0x60) for c in range(0x30A1, 0x30F7)})
DIRECT_NOUNS = set("""
かん くせ かわり かんじ ころ こと かた ことば かんがえ がわ ごろ ごと
なに なか さき すえ さい せい そば しだい わけ うえ おかげ わり
うち あたり あと あいだ まえ もの まま もと もん よう すべて
ため とおり とき とこ てき つもり ところ たび ついで ほう ほか へん
はなし はず ひと ふう ぶん べつ どおり どき どころ
""".split())
SUFFIX_NOUNS = set("がわ ごろ ごと てき ぶん どおり どき どころ".split())
NOMINALIZED = "の（準体）"
PUNCTUATION = set("、。・!?？！…ー〜～")


class Token(NamedTuple):
    surface: str
    reading: str
    lemma: str
    pos: str


# Entries whose common spoken surface has a different dictionary reading.
SPOKEN_NOUNS = dict(zip("こっち そっち あっち どっち とこ もん".split(),
                        "こちら そちら あちら どちら ところ もの".split()))


@dataclass
class Counts:
    nouns: Counter = field(default_factory=Counter)
    pairs: Counter = field(default_factory=Counter)
    longest: Counter = field(default_factory=Counter)
    before_comma: Counter = field(default_factory=Counter)
    lemmas: Counter = field(default_factory=Counter)


def katakana_to_hiragana(text):
    return text.translate(KANA)


def dictionary_nouns(tables):
    raw = tables.read_text(encoding="utf-8")

    def entries(name):
        section = raw.split(f"const {name}:", 1)[1].split("\n];", 1)[0]
        return dict(re.findall(r'\("([^"]*)", "([^"]*)"\)', section))

    nouns = defaultdict(list)
    direct = entries("ABSTRACT_MAP")
    assert DIRECT_NOUNS <= set(direct.values()), DIRECT_NOUNS - set(direct.values())
    for stroke, reading in direct.items():
        if reading in DIRECT_NOUNS:
            nouns[reading].append(stroke)
    for stroke, reading in entries("ABSTRACT_MAP_RIGHT").items():
        if reading:
            nouns[NOMINALIZED if reading == "の" else reading].append(f"STN-{stroke}*")
    for left, forms in {
        "K": "ここ こっち こちら これ",
        "S": "そこ そっち そちら それ",
        "SK": "あそこ あっち あちら あれ",
        "TN": "どこ どっち どちら どれ",
    }.items():
        for right, form in zip(("KAU", "TI", "STA", "STIA"), forms.split()):
            nouns[form].append(f"{left}-{right}")
    return nouns


# Use surface forms for suffixes. Readings merge selected orthographic variants.
ORTHOGRAPHY = {
    "位": "くらい", "程": "ほど", "迄": "まで", "丈": "だけ",
    "許り": "ばかり", "等": "など", "乃至": "ないし", "也": "なり",
}
COMPOUND_SUFFIXES = set("""
について によって にとって において により による によると における にして にかけて
に対して に対する に対し に関して に関する に伴って に伴い に基づいて
として という といった としては としても としての っていう ってこと
なの なのは なのか なのに なので ではない じゃない である であった
だ です だった でした でしょう だろう でしょ だろ んだ んです
だけど ですけど だったけど でしたけど であるけど なんだけど
ですが だが だね ですね だよ ですよ だよね ですよね
だったら なら ならば というのは かもしれない かもしれません じゃなかった
""".split())
COMPOUND_PREFIXES = {word[:k] for word in COMPOUND_SUFFIXES for k in range(1, len(word) + 1)}
VERB_COMPONENTS = {"おいて", "かんして", "ついて", "とって", "よって"}


def gsd_blocks(paths):
    for path in paths:
        for sentence in sentences(path):
            block = []
            for token in sentence:
                info = token.misc.get("UnidicInfo", "").split(",")
                lemma = info[1] if len(info) > 1 else token.form
                reading = info[0] if info and info[0] else token.form
                block.append(Token(token.form, katakana_to_hiragana(reading), lemma, token.xpos))
                if not token.joins_next:
                    yield block
                    block = []
            if block:
                yield block


def nucc_blocks(archive):
    with ZipFile(archive) as source:
        name, = (name for name in source.namelist() if name.endswith("/corpus.xml"))
        with source.open(name) as xml:
            for _, element in iterparse(xml, events=("end",)):
                if element.tag == "u":
                    block = []
                    for node in element:
                        if node.tag != "s" or not node.get("t"):
                            if block:
                                yield block
                                block = []
                            continue
                        surface = node.get("t")
                        block.append(Token(surface, katakana_to_hiragana(node.get("e") or surface),
                                           node.get("l", surface), node.get("p", "")))
                    if block:
                        yield block
                    element.clear()
                elif element.tag in {"us", "meidai"}:
                    element.clear()


def noun_reading(token, nouns):
    surface, reading, _, pos = token
    if surface == "の" and pos.startswith("助詞-準体"):
        return NOMINALIZED
    if reading == "よう" and pos == "形状詞-助動詞語幹":
        return reading
    if not pos.startswith(("名詞-普通名詞", "代名詞")):
        if reading not in SUFFIX_NOUNS or not pos.startswith("接尾辞-"):
            return None
    if SPOKEN_NOUNS.get(surface) == reading:
        return surface
    return reading if reading in nouns else None


COMPOUND_SPELLINGS = {
    "依っ": "よっ", "因っ": "よっ", "拠っ": "よっ", "就い": "つい", "付い": "つい",
    "取っ": "とっ", "言う": "いう", "云う": "いう", "於い": "おい",
    "依る": "よる", "因る": "よる", "拠る": "よる", "依り": "より", "因り": "より",
    "拠り": "より", "言っ": "いっ", "云っ": "いっ",
}


def spelling(token):
    if token.pos.startswith("助詞-"):
        return ORTHOGRAPHY.get(token.surface, token.surface)
    return COMPOUND_SPELLINGS.get(token.surface, token.surface)


def matches(block, start):
    """Yield particle chains and listed expressions, with their token ends."""
    first = block[start]
    for end in range(start + 1, min(len(block), start + 6) + 1):
        token = block[end - 1]
        if not token.pos.startswith("助詞-") or token.surface in PUNCTUATION:
            break
        surface = "".join(spelling(part) for part in block[start:end])
        if surface not in VERB_COMPONENTS:
            yield surface, end
    # Add the listed constructions that begin with a particle or auxiliary.
    phrase = ""
    for end in range(start + 1, min(len(block), start + 6) + 1):
        phrase += spelling(block[end - 1])
        if phrase not in COMPOUND_PREFIXES:
            break
        if phrase not in COMPOUND_SUFFIXES:
            continue
        if first.pos.startswith(("助動詞", "助詞-")):
            yield phrase, end


def collect(blocks, nouns):
    counts = Counts()
    for block in blocks:
        for index, token in enumerate(block):
            noun = noun_reading(token, nouns)
            if noun is None:
                continue
            counts.nouns[noun] += 1
            counts.lemmas[noun, token.lemma] += 1
            start = index + 1
            if start == len(block) or noun == NOMINALIZED:
                continue
            found = set(matches(block, start))
            if not found:
                continue
            suffix, _ = max(found, key=lambda hit: (hit[1], len(hit[0]), hit[0]))
            counts.longest[noun, suffix] += 1
            for suffix, end in found:
                counts.pairs[noun, suffix] += 1
                if end < len(block) and block[end].surface == "、":
                    counts.before_comma[noun, suffix] += 1
    return counts


def write_tsv(path, header, rows):
    with path.open("w", encoding="utf-8", newline="") as output:
        writer = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow(header)
        writer.writerows(rows)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--gsd", type=Path, nargs="+", required=True)
    cli.add_argument("--nucc", type=Path, required=True)
    cli.add_argument("--output", type=Path, required=True)
    cli.add_argument("--tables", type=Path, default=Path("src/tables.rs"))
    args = cli.parse_args()
    nouns = dictionary_nouns(args.tables)
    gsd = collect(gsd_blocks(args.gsd), nouns)
    nucc = collect(nucc_blocks(args.nucc), nouns)
    labels = gsd.pairs.keys() | nucc.pairs.keys()
    candidate_strokes = Path("docs/research/general-particle-strokes.tsv")
    with candidate_strokes.open(encoding="utf-8") as source:
        candidates = {row["読み"] for row in csv.DictReader(source, delimiter="\t")}
    proposal = Path("docs/research/particle-layout-regular.md").read_text(encoding="utf-8")
    thumb_grid = re.search(r"^\| 左＼右[^\n]*(?:\n\|[^\n]*)+", proposal, re.M)
    proposal_readings = {
        cell.strip().replace("**", "")
        for line in thumb_grid.group().splitlines()[2:]
        for cell in line.strip("|").split("|")[1:]
    }
    proposal_readings -= {
        "打鍵なし", "Space", "Enter", "Tab", "な（連体）", "ん（ひらがな固定）",
    } | PUNCTUATION
    suffixes = candidates | COMPOUND_SUFFIXES | proposal_readings | VERB_COMPONENTS | {
        suffix for _, suffix in labels
    }

    summary = []
    for suffix in suffixes:
        row = [suffix]
        for corpus in (gsd, nucc):
            hits = {noun: corpus.pairs[noun, suffix] for noun in nouns if corpus.pairs[noun, suffix]}
            top_nouns = sorted(hits.items(), key=lambda item: (-item[1], item[0]))[:4]
            row.extend((
                sum(hits.values()),
                len(hits),
                sum(corpus.longest[noun, suffix] for noun in hits),
                sum(corpus.before_comma[noun, suffix] for noun in hits),
                " ".join(f"{noun}={count}" for noun, count in top_nouns),
            ))
        summary.append(row)

    args.output.mkdir(parents=True, exist_ok=True)
    write_tsv(
        args.output / "abbreviated-noun-suffixes.tsv",
        ["suffix"] + [
            f"{corpus}_{label}"
            for corpus in ("gsd", "nucc")
            for label in ("count", "noun_types", "longest", "before_comma", "top_nouns")
        ],
        sorted(summary, key=lambda row: (-row[1], -row[6], row[0])),
    )
    write_tsv(
        args.output / "abbreviated-noun-suffix-pairs.tsv",
        ["noun_reading", "suffix", "gsd_count", "nucc_count", "gsd_longest", "nucc_longest"],
        [
            (noun, suffix, gsd.pairs[noun, suffix], nucc.pairs[noun, suffix],
             gsd.longest[noun, suffix], nucc.longest[noun, suffix])
            for noun, suffix in sorted(labels)
        ],
    )
    inventory = []
    for noun, strokes in sorted(nouns.items()):
        row = [noun, " ".join(strokes), gsd.nouns[noun], nucc.nouns[noun]]
        for corpus in (gsd, nucc):
            lemmas = [(lemma, count) for (reading, lemma), count in corpus.lemmas.items() if reading == noun]
            top_lemmas = sorted(lemmas, key=lambda item: (-item[1], item[0]))[:8]
            row.append(" ".join(f"{lemma}={count}" for lemma, count in top_lemmas))
        inventory.append(row)
    write_tsv(
        args.output / "abbreviated-noun-inventory.tsv",
        ["noun_reading", "strokes", "gsd_count", "nucc_count", "gsd_top_lemmas", "nucc_top_lemmas"],
        inventory,
    )
    for label, corpus in (("GSD", gsd), ("NUCC", nucc)):
        observed = sum(bool(n) for r, n in corpus.nouns.items() if r != NOMINALIZED)
        print(label, f"noun_types={observed}/{len(nouns) - 1}",
              f"nouns={corpus.nouns.total() - corpus.nouns[NOMINALIZED]}",
              f"matched={corpus.longest.total()}", f"nominalized={corpus.nouns[NOMINALIZED]}")


if __name__ == "__main__":
    main()
