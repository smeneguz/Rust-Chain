# Node

## Binary

The `chaincore` library holds the blockchain logic. The `rustchain` binary handles what belongs to a single process: command line arguments, configuration files and user messages. Each command lives in its own module and exposes `Args` and `exec`.
