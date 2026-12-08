#!/usr/bin/env python3
"""Change le numéro de version de Corde partout où il est écrit « en dur ».

    python3 -I packaging/bump-version.py 1.14.1 1.15.0

Ne touche qu'aux endroits listés ci-dessous, et vérifie que chacun s'y trouve le nombre de
fois attendu : une mention historique (« corrigé en 1.14.1 ») n'est jamais réécrite, et un
endroit oublié se voit tout de suite. Restent à écrire à la main : la section du
`CHANGELOG.md` (sans elle, la CI ne publie pas la version), l'en-tête, la ligne « Version
actuelle » et les « Nouveautés » de `docs/PRESENTATION.md`, `docs/STATUS.md`.

Ensuite : `cargo metadata --locked` à la racine et dans `apps/desktop/src-tauri`, et
`python3 -I packaging/docker/check-guide.py`.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# (fichier, motif avec {v} à la place du numéro, nombre d'occurrences attendu ; None :
# compté autrement, voir LOCKS)
PLACES = [
    ("Cargo.toml", 'version = "{v}"', 1),
    ("apps/desktop/src-tauri/Cargo.toml", 'version = "{v}"', 1),
    ("apps/desktop/src-tauri/tauri.conf.json", '"version": "{v}"', 1),
    ("package.json", '"version": "{v}"', 1),
    ("packages/protocol/package.json", '"version": "{v}"', 1),
    ("packages/ui/package.json", '"version": "{v}"', 1),
    ("apps/mobile/package.json", '"version": "{v}"', 1),
    ("apps/mobile/ios/App/App.xcodeproj/project.pbxproj", "MARKETING_VERSION = {v};", 4),
    ("apps/desktop/README.md", '// → "{v}"', 1),
    ("apps/desktop/README.md", '"current_version": "{v}"', 1),
    ("crates/corde-server/src/races/sources.rs", "`Corde/{v} (+https", 1),
    ("packages/ui/src/mobile/env.ts", "`Corde/{v} (+https", 1),
    ("docs/ANDROID.md", "> Version {v} —", 1),
    ("docs/ANDROID.md", "Corde_{v}_android.apk", 1),
    ("docs/ANDROID.md", "(**Corde {v}**)", 1),
    ("docs/IOS.md", "> Version {v} —", 1),
    ("docs/IOS.md", "`apps/mobile/package.json` ({v})", 1),
    ("docs/IOS.md", "iPhone, {v}, schéma", 1),
    ("docs/SERVEUR.md", "download/v{v}/", 1),
    ("docs/SERVEUR.md", "corde-server-{v}-linux-arm64", 6),
    ("docs/SYNOLOGY.md", "corde-server-{v}-docker-x64.tar.gz", 1),
    ("docs/SYNOLOGY.md", "`corde-server:{v}`", 1),
    ("docs/SYNOLOGY.md", "par son numéro (`{v}`)", 1),
    ("docs/TESTING-ON-PC.md", "Corde_{v}_x64-setup.exe", 1),
    ("docs/TESTING-ON-PC.md", "« Corde {v} »", 1),
]

# Dans les fichiers de verrouillage : la version de chaque paquet du projet, et d'eux seuls.
LOCKS = ["Cargo.lock", "apps/desktop/src-tauri/Cargo.lock"]
OURS = re.compile(r'(name = "corde(?:-[a-z]+)?"\nversion = ")([^"]+)(")')


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    old, new = sys.argv[1], sys.argv[2]
    for v in (old, new):
        if not re.fullmatch(r"\d+\.\d+\.\d+", v):
            print(f"numéro de version attendu (1.2.3), reçu : {v}")
            return 2

    texts: dict[str, str] = {}

    def text(path: str) -> str:
        if path not in texts:
            texts[path] = (ROOT / path).read_text(encoding="utf-8")
        return texts[path]

    problems = []
    total = 0
    for path, pattern, expected in PLACES:
        before, after = pattern.format(v=old), pattern.format(v=new)
        found = text(path).count(before)
        if found != expected:
            problems.append(f"{path} : « {before} » trouvé {found} fois, attendu {expected}")
            continue
        texts[path] = text(path).replace(before, after)
        total += found
    for path in LOCKS:
        versions = [m.group(2) for m in OURS.finditer(text(path))]
        if not versions or any(v != old for v in versions):
            problems.append(f"{path} : paquets du projet en {sorted(set(versions))}, attendu {old}")
            continue
        texts[path] = OURS.sub(lambda m: m.group(1) + new + m.group(3), text(path))
        total += len(versions)
    if problems:
        print("Rien n'a été modifié :")
        for p in problems:
            print("  -", p)
        return 1
    for path, content in texts.items():
        (ROOT / path).write_text(content, encoding="utf-8")
    print(f"{old} → {new} : {total} endroits dans {len(texts)} fichiers.")
    print("À écrire à la main : CHANGELOG.md, docs/PRESENTATION.md (en-tête, « Version actuelle »,")
    print("« Nouveautés »), docs/STATUS.md.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
