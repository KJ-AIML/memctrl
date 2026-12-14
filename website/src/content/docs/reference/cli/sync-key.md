---
title: "memctrl sync-key"
description: "Your sync key: what you export on one of your machines arrives active on the others"
sidebar:
  label: "sync-key"
editUrl: false
---

Your sync key: what you export on one of your machines arrives active on the others

```text
memctrl sync-key [OPTIONS] <COMMAND>
```

## Subcommands

| Subcommand | What it does |
| --- | --- |
| [`init`](#memctrl-sync-key-init) | Make a key on this machine (does nothing if one exists) |
| [`show`](#memctrl-sync-key-show) | Print the key, to copy to your other machines. Only a person, in a terminal |
| [`set`](#memctrl-sync-key-set) | Paste the key from your other machine. Only a person, in a terminal |
| [`status`](#memctrl-sync-key-status) | Whether this machine has a key, and its id (never the key) |

### `memctrl sync-key init`

Make a key on this machine (does nothing if one exists)

```text
memctrl sync-key init [OPTIONS]
```

### `memctrl sync-key show`

Print the key, to copy to your other machines. Only a person, in a terminal

```text
memctrl sync-key show [OPTIONS]
```

### `memctrl sync-key set`

Paste the key from your other machine. Only a person, in a terminal

```text
memctrl sync-key set [OPTIONS]
```

| Option | Description | Default | Environment |
| --- | --- | --- | --- |
| `--replace` | Replace a different key already on this machine |  |  |

### `memctrl sync-key status`

Whether this machine has a key, and its id (never the key)

```text
memctrl sync-key status [OPTIONS]
```

Every command also takes the [global options](/memctrl/reference/cli/#global-options) `--db` and `--rc`.

<sub>Generated from `memctrl 2.10.0` by `website/scripts/gen-cli.mjs`.</sub>
