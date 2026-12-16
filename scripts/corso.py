#!/usr/bin/env python3
"""Strumenti locali per lo studio; richiede solo la libreria standard Python."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
LESSONS = json.loads((ROOT / "docs/studio/lezioni.json").read_text())
TOOLCHAIN = "1.88.0"


def run(*args: str, **kwargs: Any) -> subprocess.CompletedProcess[Any]:
    """Esegue un comando dalla radice del progetto; solleva un errore se fallisce."""
    return subprocess.run(args, cwd=ROOT, check=True, **kwargs)


def read_json(path: Path) -> Any:
    """Legge un file JSON."""
    return json.loads(path.read_text())


def write_json(path: Path, value: Any) -> None:
    """Scrive un file JSON leggibile solo dal proprietario: può contenere chiavi private."""
    path.write_text(json.dumps(value, indent=2) + "\n")
    path.chmod(0o600)


def lab_path(name: str) -> Path:
    """Restituisce la cartella del laboratorio `name` dentro `.studio/`.

    Accetta un nome, non un percorso: tutti i dati restano nell'area ignorata da Git.
    """
    if not name or not all(c.isascii() and (c.isalnum() or c in "-_") for c in name):
        raise ValueError(
            "Usa un nome laboratorio con lettere, numeri, trattini o underscore."
        )
    return ROOT / ".studio" / name


def build() -> Path:
    """Compila il nodo e restituisce il percorso dell'eseguibile."""
    run("cargo", "build", "--locked", "-p", "rustchain")
    metadata = json.loads(
        run(
            "cargo",
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            capture_output=True,
            text=True,
        ).stdout
    )
    suffix = ".exe" if os.name == "nt" else ""
    return Path(metadata["target_directory"]) / "debug" / ("rustchain" + suffix)


def demo_init(args: argparse.Namespace) -> None:
    """Prepara due nodi con genesi comune e fondi, senza sovrascrivere dati esistenti."""
    destination = lab_path(args.lab)
    if destination.exists():
        raise ValueError(
            f"{destination} esiste già. Riutilizzalo o scegli --lab con un altro nome."
        )
    binary = build()
    destination.parent.mkdir(exist_ok=True)
    # Preparazione temporanea: non lascia un laboratorio parzialmente configurato.
    with tempfile.TemporaryDirectory(
        prefix="prepara-", dir=destination.parent
    ) as temporary:
        staging = Path(temporary)
        staging.chmod(0o700)
        nodes = [staging / "nodo-1", staging / "nodo-2"]
        for node in nodes:
            # CWD isolata: ignora eventuali templates/ personali del progetto.
            subprocess.run(
                [str(binary), "create-config", str(node)],
                cwd=staging,
                check=True,
                stdout=subprocess.DEVNULL,
            )
            node.chmod(0o700)
        configs = [read_json(node / "config.json") for node in nodes]
        keys = [config["node_identity"]["public"] for config in configs]
        genesis = read_json(nodes[0] / "genesis.json")
        genesis["coinbase"] = [{"address": key, "amount": 1000} for key in keys]
        if args.consenso == "poa":
            genesis["consensus"] = {
                "engine": "poa",
                "config": {"block_time": 2000, "validators": keys},
            }
        else:
            genesis["consensus"] = {
                "engine": "pow",
                "config": {
                    "difficulty": 12,
                    "reward": 50,
                    "block_time": 2000,
                    "adjustment_interval": 10,
                },
            }
        for i, (node, config) in enumerate(zip(nodes, configs)):
            config.update(
                host="127.0.0.1",
                port=args.porta + i,
                mining=True,
                nodes=[f"/ip4/127.0.0.1/tcp/{args.porta + 1 - i}"],
            )
            write_json(node / "config.json", config)
            write_json(node / "genesis.json", genesis)
        staging.rename(destination)
    print(f"Laboratorio {args.consenso.upper()} pronto: {destination}")
    print(f"Terminale 1: python3 scripts/corso.py nodo 1 --lab {args.lab}")
    print(f"Terminale 2: python3 scripts/corso.py nodo 2 --lab {args.lab}")
    addresses(args)


def addresses(args: argparse.Namespace) -> None:
    """Stampa le chiavi pubbliche dei due nodi e un comando `send` pronto da copiare."""
    directory = lab_path(args.lab)
    keys = [
        read_json(directory / f"nodo-{i}" / "config.json")["node_identity"]["public"]
        for i in (1, 2)
    ]
    for i, key in enumerate(keys, 1):
        print(f"Chiave pubblica nodo {i}: {key}")
    print(f"Nella console del nodo 1: send {keys[1]} 100 1")


def node(args: argparse.Namespace) -> None:
    """Sostituisce il processo corrente con un nodo del laboratorio e la sua console."""
    directory = lab_path(args.lab) / f"nodo-{args.numero}"
    if not (directory / "config.json").is_file():
        raise ValueError(
            "Laboratorio non trovato: esegui prima demo-init con lo stesso --lab."
        )
    binary = build()
    environment = os.environ.copy()
    environment.setdefault("RUST_LOG", "info")
    os.chdir(ROOT)
    os.execve(str(binary), [str(binary), "run", str(directory)], environment)


def list_lessons(_args: argparse.Namespace) -> None:
    """Elenca le 20 sessioni."""
    for item in LESSONS:
        print(f"{item['numero']:02} · {item['titolo']}")


def lesson(args: argparse.Namespace) -> None:
    """Mostra materiali, esercizio e riferimenti Git di una sessione."""
    item = LESSONS[args.numero - 1]
    print(f"{item['numero']:02} · {item['titolo']}")
    print(f"Slide: {ROOT / 'docs/slides/it' / f'sessione-{args.numero}.pdf'}")
    print(f"Esercizio: {item['esercizio']}")
    print(f"Ripasso: {item['domanda']}")
    for path in item["file"]:
        print(f"Codice finale: {path}")
    if item["inizio"]:
        print(f"Storia: git log --reverse --oneline {item['inizio']}..{item['fine']}")
        print(f"Soluzione: git diff {item['inizio']} {item['fine']} -- chaincore/ bin/")
        print(f"Per iniziare: python3 scripts/corso.py worktree {args.numero}")
    else:
        print("Esercizi autonomi: segui docs/studio/PERCORSO.md.")


def worktree(args: argparse.Namespace) -> None:
    """Crea un ramo e un worktree al commit iniziale o finale di una sessione."""
    commit = LESSONS[args.numero - 1][args.fase]
    if commit is None:
        raise ValueError(
            "Questa sessione usa esercizi autonomi; vedi docs/studio/PERCORSO.md."
        )
    name = f"sessione-{args.numero:02}-{args.fase}"
    destination = ROOT / ".studio/esercizi" / name
    destination.parent.mkdir(parents=True, exist_ok=True)
    run("git", "worktree", "add", "-b", f"esercizi/{name}", str(destination), commit)
    print(f"Esercizio pronto in {destination}")
    print(f"In quella cartella: cargo +{TOOLCHAIN} test --workspace --locked")


def doctor(_args: argparse.Namespace) -> None:
    """Controlla strumenti, materiali delle sessioni e commit di riferimento."""
    failed = False
    for executable, arguments in (
        ("git", ["--version"]),
        ("cargo", ["--version"]),
        ("rustc", ["--version"]),
        ("python3", ["--version"]),
    ):
        if not shutil.which(executable):
            print(f"MANCANTE: {executable}")
            failed = True
            continue
        try:
            run(executable, *arguments)
        except subprocess.CalledProcessError:
            failed = True
    for item in LESSONS:
        n = item["numero"]
        paths = list(item["file"])
        for extension in ("md", "pdf"):
            paths += [
                f"docs/slides/it/sessione-{n}.{extension}",
                f"docs/slides/en/session-{n}.{extension}",
            ]
        for path in paths:
            if not (ROOT / path).is_file():
                print(f"MANCANTE: {path}")
                failed = True
        for phase in ("inizio", "fine"):
            if item[phase] and shutil.which("git"):
                try:
                    run("git", "cat-file", "-e", item[phase] + "^{commit}")
                except subprocess.CalledProcessError:
                    failed = True
    if failed:
        raise ValueError("Controlli incompleti: consulta README.md per il setup.")
    print("OK: strumenti, materiali delle 20 sessioni e riferimenti Git disponibili.")
    print(
        "Prossimo passo: make test (verifica anche compilazione e test di rete locali)."
    )


def main() -> int:
    """Interpreta la riga di comando ed esegue il sottocomando scelto."""
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser(
        "doctor", help="Controlla strumenti, slide e commit"
    ).set_defaults(func=doctor)
    listing = commands.add_parser("lezioni", help="Elenca le sessioni")
    listing.set_defaults(func=list_lessons)
    info = commands.add_parser("lezione", help="Mostra materiali e obiettivi")
    info.add_argument("numero", type=int, choices=range(1, 21))
    info.set_defaults(func=lesson)
    exercise = commands.add_parser(
        "worktree", help="Crea un ramo e una cartella per esercitarsi"
    )
    exercise.add_argument("numero", type=int, choices=range(1, 21))
    exercise.add_argument("--fase", choices=("inizio", "fine"), default="inizio")
    exercise.set_defaults(func=worktree)
    setup = commands.add_parser(
        "demo-init", help="Prepara due nodi senza sovrascrivere dati"
    )
    setup.add_argument("--consenso", choices=("poa", "pow"), default="poa")
    setup.add_argument(
        "--porta", type=int, default=23101, help="Prima di due porte TCP consecutive"
    )
    setup.set_defaults(func=demo_init)
    start = commands.add_parser("nodo", help="Avvia un nodo con console interattiva")
    start.add_argument("numero", type=int, choices=(1, 2))
    start.set_defaults(func=node)
    public = commands.add_parser("indirizzi", help="Mostra solo le chiavi pubbliche")
    public.set_defaults(func=addresses)
    for command in (setup, start, public):
        command.add_argument(
            "--lab", default="demo", help="Nome del laboratorio in .studio/"
        )
    args = parser.parse_args()
    if args.command == "demo-init" and not 1024 <= args.porta <= 65534:
        parser.error(
            "--porta deve essere tra 1024 e 65534 (servono due porte consecutive)."
        )
    try:
        args.func(args)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Errore: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
