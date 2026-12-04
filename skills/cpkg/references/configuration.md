# Global Configuration Workflow

Use this workflow when the task is to configure package indexes, repository remotes, or automatic update-check preferences.

## File Location

- Global config lives at `~/.cpkg/config.toml`.
- If the file does not exist, built-in defaults are still active.
- Commands that modify the global config require the file to exist first.

## Main Commands

### Create the config file

```bash
cpkg config init
cpkg config init --force
```

Use this before any `cpkg config index ...`, `cpkg config org ...`, or `cpkg config update-check ...` edits.

### Inspect the current config

```bash
cpkg config show
cpkg config index list
```

### Manage global index sources

```bash
cpkg config index add --url https://mirror.example.com/cpkg_index.json
cpkg config index add --path /tmp/cpkg_index.json --position 1
cpkg config index set 1 --url https://mirror.example.com/cpkg_index.json --cache-path indexes/mirror.json
cpkg config index remove 2
cpkg config index move 3 1
```

Rules:
- Index sources are tried in order.
- Each source must set either `path` or `url`.
- `cache_path` only makes sense with `url`.

### Manage named org sources

```bash
cpkg config org set wtr-github --ssh-base git@github.com:HITSZ-WTRobot-Packages --https-base https://github.com/HITSZ-WTRobot-Packages
cpkg config org set wtr-github --default-protocol https
cpkg config org default set wtr-github
cpkg config org default clear
```

Rules:
- A named org source should define at least one remote base.
- The default protocol must match a defined remote base.
- Project manifests may override the org name or protocol without mutating the global defaults.

### Control automatic update checks

```bash
cpkg config update-check disable
cpkg config update-check enable
```

Rules:
- Requires an existing config file; run `cpkg config init` first if it is absent.
- Stores `[update_check] enabled = false` or `true`, preserving index/org settings. Missing preferences default to enabled.
- Ordinary commands check Wleaf666/cpkg release metadata each time before doing work, even when stderr is redirected. A confirmed newer release blocks the command; an unavailable or unverified result warns and lets it run. The check takes up to about 3 seconds and does not retry or cache results.
- `--no-update-check` skips the automatic check for one invocation without changing package networking. Commands with `--offline` skip the preflight as well.
- Help, version, `config init`, `config update-check`, and explicit `cpkg update` or `cpkg update --check` do not trigger the automatic check. Checks never install updates or create/change `config.toml`.

## Index Lookup Order

Project commands prefer package indexes in this order:

1. `[index]` overrides in `wtrproject.toml`
2. A project-local `cpkg_index.json`
3. Global index sources from `~/.cpkg/config.toml`
4. The built-in default remote index and cache

Index refresh is opt-in and separate from package synchronization: cached copies are reused unless the user passes `-u`/`--update-index`, and a download only happens automatically when no local or cached index exists.
