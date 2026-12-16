.PHONY: help doctor test lint build verifica lezioni demo nodo-1 nodo-2 indirizzi

help:
	@printf '%s\n' 'make doctor     Verifica strumenti e materiali' 'make test       Test originali del workspace' 'make lint       rustfmt e clippy' 'make build      Compila il nodo' 'make verifica   Prova automatica con due nodi reali' 'make lezioni    Elenca le 20 lezioni' 'make demo       Prepara due nodi PoA con fondi' 'make nodo-1     Avvia il primo nodo' 'make nodo-2     Avvia il secondo nodo (altro terminale)' 'make indirizzi  Mostra chiavi pubbliche e comando di trasferimento' 'python3 scripts/corso.py --help   Altri comandi, inclusi i worktree per esercitarsi'

doctor:
	python3 scripts/corso.py doctor

test:
	cargo test --workspace --locked

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked

build:
	cargo build --locked -p rustchain

verifica:
	python3 scripts/verifica_laboratorio.py

lezioni:
	python3 scripts/corso.py lezioni

demo:
	python3 scripts/corso.py demo-init

nodo-1:
	python3 scripts/corso.py nodo 1

nodo-2:
	python3 scripts/corso.py nodo 2

indirizzi:
	python3 scripts/corso.py indirizzi
