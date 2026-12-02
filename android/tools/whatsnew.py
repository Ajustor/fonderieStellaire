#!/usr/bin/env python3
"""Nouveautés d'une version pour le Play Store, tirées du CHANGELOG.

Usage : whatsnew.py CHANGELOG.md v0.29.0 > whatsnew-fr-FR

Le Play Store veut du texte brut de 500 caractères au plus : titres de
section en clair, puces « • », gras et code retirés, lignes de suite
recollées ; une puce trop longue est réduite à sa première phrase, ou
laissée de côté si même ainsi elle ne tient pas.
"""

import re
import sys

LIMIT = 500


def section(changelog: str, tag: str) -> list[str]:
    lines, keep = [], False
    for line in changelog.splitlines():
        if line == f"## {tag}" or line.startswith(f"## {tag} "):
            keep = True
            continue
        if keep and line.startswith("## "):
            break
        if keep:
            lines.append(line)
    return lines


def plain(lines: list[str]) -> list[str]:
    out: list[str] = []
    for raw in lines:
        line = raw.strip()
        if not line:
            continue
        line = re.sub(r"\*\*(.+?)\*\*", r"\1", line)
        line = re.sub(r"`([^`]*)`", r"\1", line)
        if line.startswith("### "):
            out.append(line[4:].strip() + " :")
        elif line.startswith("- "):
            out.append("• " + line[2:].strip())
        elif out:
            out[-1] += " " + line
        else:
            out.append(line)
    return out


def first_sentence(item: str) -> str:
    """« • Titre : phrase un. Phrase deux. » → « • Titre : phrase un. »"""
    cut = item.find(". ")
    return item[: cut + 1] if cut > 0 else item


def fit(items: list[str], limit: int = LIMIT) -> str:
    text = ""
    for item in items:
        for version in (item, first_sentence(item)):
            candidate = f"{text}\n{version}" if text else version
            if len(candidate) <= limit:
                text = candidate
                break
    if not text and items:
        text = items[0][: limit - 1] + "…"
    # Un titre de section seul en fin de texte ne sert à rien.
    while text.endswith(" :"):
        text = text.rsplit("\n", 1)[0] if "\n" in text else ""
    return text or "Améliorations et corrections."


def main() -> None:
    changelog_path, tag = sys.argv[1], sys.argv[2]
    with open(changelog_path, encoding="utf-8") as f:
        changelog = f.read()
    print(fit(plain(section(changelog, tag))))


if __name__ == "__main__":
    main()
