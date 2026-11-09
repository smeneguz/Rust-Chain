# Light client

A Merkle tree commits to the list of transactions of a block with a single hash, the root. The tree exists so that one transaction can be proved to belong to a block without sending the others.

Each level hashes pairs of nodes from the level below, until one node remains.
