#!/usr/bin/env python3
"""Prova end-to-end del laboratorio PoA con processi reali e dati temporanei."""

from __future__ import annotations

import functools
import json
import os
import queue
import re
import shutil
import socket
import subprocess
import sys
import threading
import time
import uuid
from pathlib import Path
from typing import Any, Callable

from corso import ROOT, build, lab_path, read_json


def free_ports() -> int:
    """Trova la prima di due porte TCP consecutive libere su 127.0.0.1."""
    for _ in range(100):
        with socket.socket() as first, socket.socket() as second:
            first.bind(("127.0.0.1", 0))
            port: int = first.getsockname()[1]
            if port >= 65535:
                continue
            try:
                second.bind(("127.0.0.1", port + 1))
                return port
            except OSError:
                continue
    raise RuntimeError("Impossibile trovare due porte consecutive libere")


def wait_until(
    predicate: Callable[[], bool], description: str, timeout: float = 30
) -> None:
    """Attende che `predicate` diventi vero; solleva RuntimeError allo scadere del timeout."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if predicate():
            return
        time.sleep(0.1)
    raise RuntimeError(f"Timeout: {description}")


def is_listening(logfile: Path) -> bool:
    """Indica se il log del nodo riporta l'apertura della porta TCP."""
    return "Listening on" in logfile.read_text()


def blocks(directory: Path) -> list[Any]:
    """Legge i blocchi completi salvati da un nodo in `chain.jsonl`."""
    path = directory / "chain.jsonl"
    if not path.exists():
        return []
    # L'ultima riga può essere in corso di scrittura da parte del nodo.
    lines = path.read_text().splitlines(keepends=True)
    return [json.loads(line) for line in lines if line.endswith("\n")]


class Node:
    """Un processo nodo reale, pilotato attraverso la sua console."""

    def __init__(self, binary: Path, directory: Path, logfile: Path) -> None:
        self.output: queue.Queue[str] = queue.Queue()
        self.log = logfile.open("w")
        self.process = subprocess.Popen(
            [str(binary), "run", str(directory)],
            cwd=ROOT,
            env=dict(os.environ, RUST_LOG="info"),
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.log,
            text=True,
            bufsize=1,
        )
        threading.Thread(target=self.read, daemon=True).start()

    def read(self) -> None:
        """Inoltra lo standard output del nodo alla coda delle risposte."""
        assert self.process.stdout is not None
        for line in self.process.stdout:
            self.output.put(line.strip())

    def command(self, command: str) -> str:
        """Invia un comando alla console e restituisce la prima riga di risposta."""
        assert self.process.stdin is not None
        self.process.stdin.write(command + "\n")
        self.process.stdin.flush()
        try:
            return self.output.get(timeout=15)
        except queue.Empty:
            raise RuntimeError(f"Nessuna risposta a {command}") from None

    def stop(self) -> None:
        """Termina il processo (forzatamente dopo 3 secondi) e chiude i flussi."""
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=3)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        for stream in (self.process.stdin, self.process.stdout):
            if stream is not None:
                stream.close()
        self.log.close()


def main() -> int:
    """Esegue la prova completa e restituisce il codice di uscita."""
    name = "verifica-" + uuid.uuid4().hex
    directory = lab_path(name)
    nodes = []
    try:
        binary = build()
        subprocess.run(
            [
                sys.executable,
                str(ROOT / "scripts/corso.py"),
                "demo-init",
                "--lab",
                name,
                "--porta",
                str(free_ports()),
            ],
            check=True,
            cwd=ROOT,
            stdout=subprocess.DEVNULL,
        )
        directories = [directory / "nodo-1", directory / "nodo-2"]
        configs = [read_json(d / "config.json") for d in directories]
        genesis = [(d / "genesis.json").read_bytes() for d in directories]
        assert genesis[0] == genesis[1], "Le genesi non coincidono"
        assert configs[0]["node_identity"] != configs[1]["node_identity"]
        before = [(d / "config.json").read_bytes() for d in directories]
        duplicate = subprocess.run(
            [
                sys.executable,
                str(ROOT / "scripts/corso.py"),
                "demo-init",
                "--lab",
                name,
            ],
            cwd=ROOT,
            capture_output=True,
            check=False,
        )
        assert duplicate.returncode != 0, "Una demo esistente deve essere rifiutata"
        assert before == [(d / "config.json").read_bytes() for d in directories]
        print(
            "OK: genesi condivisa, identità distinte e protezione da sovrascrittura",
            flush=True,
        )

        for i, path in enumerate(directories):
            logfile = directory / f"nodo-{i + 1}.log"
            nodes.append(Node(binary, path, logfile))
            # Il nodo originale effettua il dial solo all'avvio: il primo deve
            # essere già in ascolto quando parte il secondo.
            wait_until(
                functools.partial(is_listening, logfile),
                f"ascolto TCP del nodo {i + 1}",
                timeout=10,
            )

        def synchronized() -> bool:
            chains = [blocks(path) for path in directories]
            return (
                all(len(chain) >= 2 for chain in chains)
                and chains[0][1]["hash"] == chains[1][1]["hash"]
            )

        wait_until(synchronized, "produzione e propagazione dei blocchi")
        assert [node.command("balance") for node in nodes] == ["1000", "1000"]
        print("OK: nodi connessi e saldi iniziali", flush=True)
        recipient = configs[1]["node_identity"]["public"]
        response = nodes[0].command(f"send {recipient} 100 1")
        match = re.fullmatch(r"Transaction ([0-9a-f]+) added to the mempool", response)
        assert match, response
        transaction_hash = match.group(1)

        def received() -> bool:
            return all(
                transaction_hash in (path / "chain.jsonl").read_text()
                for path in directories
            )

        wait_until(received, "conferma del trasferimento su entrambi i nodi")
        balances = [int(node.command("balance")) for node in nodes]
        assert balances in ([900, 1100], [899, 1101]), balances
        print(f"OK: trasferimento confermato, saldi {balances}", flush=True)
        response = nodes[1].command(f"verify {transaction_hash}")
        assert response.startswith("Payment confirmed,"), response
        print("OK: prova di pagamento richiesta al peer", flush=True)

        nodes[1].stop()
        nodes[1] = Node(binary, directories[1], directory / "riavvio.log")
        assert int(nodes[1].command("balance")) == balances[1]
        height = len(blocks(directories[1]))
        wait_until(
            lambda: len(blocks(directories[1])) > height,
            "ripresa della catena dopo il riavvio",
        )
        print("OK: saldo persistito e produzione ripresa dopo il riavvio", flush=True)
    except (
        AssertionError,
        OSError,
        RuntimeError,
        subprocess.CalledProcessError,
    ) as error:
        print(f"ERRORE: {error}", file=sys.stderr)
        for log in directory.glob("*.log"):
            print(
                f"{log.name}:\n" + "\n".join(log.read_text().splitlines()[-12:]),
                file=sys.stderr,
            )
        return 1
    finally:
        for node in nodes:
            node.stop()
        # Il nome UUID è creato esclusivamente da questa esecuzione.
        if directory.exists():
            shutil.rmtree(directory)
    print("Laboratorio verificato. Processi arrestati e dati temporanei rimossi.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
