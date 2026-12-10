# Rust Tools and Utilities

A categorized directory of Rust-based command-line utilities, version control systems, text editors, web infrastructure, and developer tools.

> **Research snapshot:** December 2026. Repository activity, release versions, archival flags, and maintainership were verified against live GitHub/GitLab/project metadata.
>
> **Expanded source lists:** Tools from the curated list [`sts10/rust-command-line-utilities`](https://github.com/sts10/rust-command-line-utilities) and the [`rustutils`](https://github.com/rustutils) ([rustutils.com](https://rustutils.com/)) Linux userspace suite are expanded and integrated into the categories below.

## Legend

### Status labels

- **Stable** — Mature and actively maintained with recent commits or releases.
- **Active (Pre-1.0 / Beta)** — Actively developed and widely used, though still pre-1.0 or evolving rapidly.
- **Early Dev / Experimental** — Early-stage, alpha, or explicitly marked experimental; not recommended for critical workflows without testing.
- **Maintenance Mode** — Usable and occasionally updated, with low release cadence.
- **Outdated / Stale** — No meaningful commits or releases for ~1.5–3 years; not formally archived.
- **Abandoned** — No commits for 3+ years; effectively unmaintained (not formally archived on GitHub).
- **Archived** — Formally archived (read-only) by its maintainers.

### Maintainership labels

- **Large Corporate** — Maintained by or backed by a major corporation (e.g., AWS, OpenAI, Embark Studios / Nexon).
- **Startup / Commercial** — Maintained by a venture-backed startup or commercial software company.
- **Foundation / Major Org** — Governed by a formal foundation, official language project, or research institution.
- **Community (Corporate-Sponsored)** — Open-source community project with significant corporate sponsorship or full-time corporate contributors.
- **Small Volunteer Group** — Maintained by a small community organization or volunteer core team.
- **Solo Maintainer** — Primarily maintained by one individual developer (with occasional community pull requests).

## Categories

- [Version Control & Git Tooling](#version-control--git-tooling)
- [Text Editors & IDEs](#text-editors--ides)
- [Terminals, Shells & Multiplexers](#terminals-shells--multiplexers)
- [File Navigation, Listing & Management](#file-navigation-listing--management)
- [Disk Usage & Filesystem Analysis](#disk-usage--filesystem-analysis)
- [Text Viewing, Search & Manipulation](#text-viewing-search--manipulation)
- [Data Formats (CSV, JSON & HTML)](#data-formats-csv-json--html)
- [System Monitoring & Core Linux Utilities](#system-monitoring--core-linux-utilities)
- [Networking, Web & Servers](#networking-web--servers)
- [Task Runners, Process Managers & Version Managers](#task-runners-process-managers--version-managers)
- [Rust Toolchain, Auditing & Development Tools](#rust-toolchain-auditing--development-tools)
- [Python, Profiling, Security & Code Analysis](#python-profiling-security--code-analysis)
- [Documentation, Calculators & Everyday Utilities](#documentation-calculators--everyday-utilities)

---

## Version Control & Git Tooling

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [jj (Jujutsu)](https://github.com/jj-vcs/jj) | Git-compatible version control system with first-class conflicts, automatic rebasing, and simple mental model. | **Active (Pre-1.0 / Beta)** — v0.48.0 (Dec 2026); widely adopted, GA internally at Google. | **Community (Corporate-Sponsored)** — `jj-vcs` community org; originally created at Google (still a major sponsor/user) alongside East River Source Control. |
| [gitoxide](https://github.com/GitoxideLabs/gitoxide) | Pure-Rust, lean, fast, and memory-safe implementation of Git (`gix` CLI and library crates). | **Active (Pre-1.0 / Beta)** — v0.62.0 (Nov 2026); libraries widely used (e.g., Cargo, GitButler), CLI still maturing. | **Community (Corporate-Sponsored)** — `GitoxideLabs`; led by Sebastian Thiel (`Byron`), employed full-time by GitButler. |
| [grit](https://github.com/gitbutlerapp/grit) | From-scratch pure-Rust reimplementation of Git (`grit-lib` and CLI). | **Early Dev / Experimental** — v0.5.33 (Nov 2026); active commits, explicitly marked experimental ("use at your own risk"). | **Startup / Commercial** — GitButler (venture-backed developer tools company). |
| [Pijul](https://pijul.org/) | Sound, distributed version control system based on a mathematical theory of patches rather than snapshots. | **Active (Pre-1.0 / Beta)** — `1.0.0-beta` series; active development toward 1.0 on `nest.pijul.com`. | **Small Volunteer Group** — Created and led by Pierre-Étienne Meunier and Florent Becker. |
| [sem](https://github.com/Ataraxy-Labs/sem) | Semantic version control CLI layered over Git providing Tree-sitter entity-level diffs, blame, and impact analysis. | **Active (Pre-1.0 / Beta)** — v0.30.1 (Nov 2026); rapidly evolving, focused on developer and AI-agent workflows. | **Startup / Commercial** — Ataraxy Labs Inc. (startup founded in 2025). |
| [gitui](https://github.com/gitui-org/gitui) | Fast keyboard-driven terminal UI for Git (moved from `extrawurst/gitui`). | **Stable** — v0.28.1 (Mar 2026); commits through Oct 2026. | **Small Volunteer Group** — `gitui-org` volunteer maintainers. |
| [delta](https://github.com/dandavison/delta) | Syntax-highlighting pager for `git`, `diff`, `blame`, and `grep`/`ripgrep` output. | **Stable** — v0.23.0 (Nov 2026); very mature and actively maintained. | **Solo Maintainer** — Dan Davison with community contributors. |
| [difftastic](https://github.com/Wilfred/difftastic) | Structural diff tool that parses code with Tree-sitter to compare syntax rather than raw lines. | **Stable** — v0.72.0 (Oct 2026); actively maintained. | **Solo Maintainer** — Wilfred Hughes with community contributors. |
| [git-cliff](https://github.com/orhun/git-cliff) | Customizable changelog generator driven by Conventional Commits and Git history. | **Stable** — v2.14.2 (Sep 2026); actively maintained. | **Solo Maintainer** — Orhun Parmaksız with community contributors. |
| [dura](https://github.com/tkellogg/dura) | Background daemon that snapshots uncommitted Git changes to separate branches so work is not lost. | **Maintenance Mode** — Last prerelease v0.2.0-rc1 (Jun 2022); sporadic maintenance commits (Mar 2026). | **Solo Maintainer** — Tim Kellogg. |
| [onefetch](https://github.com/o2sh/onefetch) | Command-line Git repository summary tool displaying project info and language statistics. | **Stable** — v3.3.0 (Nov 2026); actively maintained. | **Small Volunteer Group** — Led by Ossama Hjaji with community contributors. |
| [rustutils/git-lfs](https://github.com/rustutils/git-lfs) | Rust reimplementation of Git Large File Storage (GitHub mirror of `gitlab.com/rustutils/git-lfs`). | **Early Dev / Experimental** — v0.14.0 (Dec 2026); new project started May 2026, active commits. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |

---

## Text Editors & IDEs

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [Zed](https://github.com/zed-industries/zed) | High-performance, GPU-accelerated, multiplayer desktop code editor from the creators of Atom and Tree-sitter. | **Stable** — v1.31.0 (Dec 2026); very high development velocity. | **Startup / Commercial** — Zed Industries (venture-backed company). |
| [Helix](https://github.com/helix-editor/helix) | Post-modern modal terminal text editor with built-in Tree-sitter, LSP, and Kakoune-inspired selection-first editing. | **Stable** — v25.07.1 (Jul 2025); very active commits through Nov 2026. | **Small Volunteer Group** — `helix-editor` community core team. |
| [Lapce](https://github.com/lapce/lapce) | Native, GPU-accelerated desktop code editor written in Rust using the Floem UI toolkit, with built-in modal editing and remote dev. | **Active (Pre-1.0 / Beta)** — v0.4.6 (Jan 2026); ongoing commits through Nov 2026. | **Small Volunteer Group** — `lapce` community organization (no full-time corporate backing). |
| [red](https://github.com/codersauce/red) | Zero-config, Vim-like modal terminal text editor in a single Rust binary with code intelligence and optional AI agent panes. | **Early Dev / Experimental** — v0.12.0 (Nov 2026); actively developed early-stage editor. | **Small Volunteer Group** — `codersauce` organization. |
| [nevi](https://github.com/anthonyamaro15/nevi) | Fast terminal editor inspired by Neovim and Zed with Vim keybind parity testing, built-in LSP, and Tree-sitter. | **Early Dev / Experimental** — v0.4.1 (Nov 2026); active early development. | **Solo Maintainer** — Anthony Amaro. |
| [amp](https://github.com/jmacdonald/amp) | Vi/Vim-inspired terminal text editor aiming for zero-configuration completeness. | **Maintenance Mode** — v0.7.1 (Sep 2024); occasional commits through Jun 2026. | **Solo Maintainer** — Jordan MacDonald. |
| [kibi](https://github.com/ilai-deutel/kibi) | Minimalist terminal text editor written in ≤1,024 lines of Rust with syntax highlighting. | **Stable** — v0.3.3 (Feb 2026); small, intentionally scoped and maintained. | **Solo Maintainer** — Ilaï Deutel. |
| [pepper](https://git.sr.ht/~lessa/pepper) | Simple, opinionated modal code editor for the terminal (moved from archived GitHub repo `vamolessa/pepper`). | **Abandoned** — Moved to SourceHut; no commits since Apr 2023. | **Solo Maintainer** — Matheus Lessa. |
| [xi-editor](https://github.com/xi-editor/xi-editor) | Experimental editor backend written in Rust (originally created at Google). | **Abandoned** — Last commit Aug 2023; core development ceased years earlier, no releases. | **Small Volunteer Group** — Originally Google; later abandoned community org. |
| [zee](https://github.com/zee-editor/zee) | Modern terminal text editor written in Rust. | **Outdated / Stale** — No releases; last commit Feb 2025. | **Solo Maintainer** — `zee-editor` volunteer author. |

---

## Terminals, Shells & Multiplexers

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [Alacritty](https://github.com/alacritty/alacritty) | Cross-platform, OpenGL hardware-accelerated terminal emulator focused on simplicity and performance. | **Stable** — v0.17.0 (Apr 2026); active commits through Dec 2026. | **Small Volunteer Group** — `alacritty` volunteer maintainers. |
| [WezTerm](https://github.com/wezterm/wezterm) | GPU-accelerated cross-platform terminal emulator and multiplexer configured in Lua (moved from `wez/wezterm`). | **Stable** — Active commits through Dec 2026; last tagged stable release was `20240203` (most users track nightly builds). | **Solo Maintainer** — Led by Wez Furlong under the `wezterm` org with community PRs. |
| [Rio](https://github.com/raphamorim/rio) | Hardware-accelerated terminal emulator built for desktops and browsers. | **Active (Pre-1.0 / Beta)** — v0.5.32 (Nov 2026); very active development. | **Solo Maintainer** — Raphael Amorim with community contributors. |
| [Nushell](https://github.com/nushell/nushell) | Modern cross-platform shell that passes structured data (tables, records) through pipelines instead of raw text. | **Active (Pre-1.0 / Beta)** — v0.117.0 (Nov 2026); very active monthly releases. | **Small Volunteer Group** — `nushell` community core team. |
| [Starship](https://starship.rs/) | Minimal, fast, and customizable prompt compatible with bash, zsh, fish, PowerShell, Nushell, and more ([`starship/starship`](https://github.com/starship/starship)). | **Stable** — v1.27.0 (Oct 2026); actively maintained. | **Small Volunteer Group** — `starship` community organization. |
| [Zellij](https://github.com/zellij-org/zellij) | Batteries-included terminal workspace and multiplexer with layouts, floating panes, and WebAssembly plugins. | **Stable** — v0.46.1 (Nov 2026); very actively maintained. | **Small Volunteer Group** — `zellij-org` community team led by Aram Drevekenin. |
| [Atuin](https://github.com/atuinsh/atuin) | Encrypted, synced, SQLite-backed shell history and AI agent session tracker replacing standard shell history (moved from `ellie/atuin`). | **Stable** — v18.26.0 (Dec 2026); very high release cadence. | **Startup / Commercial** — Atuin (venture-backed company founded by Ellie Huxtable; open-source MIT CLI with hosted sync). |
| [McFly](https://github.com/cantino/mcfly) | Neural-network-ranked shell history search replacing `Ctrl-R`. | **Stable** — v0.9.4 (Dec 2025); commits through Sep 2026. | **Solo Maintainer** — Andrew Cantino. |
| [intelli-shell](https://github.com/lasantosr/intelli-shell) | Interactive command bookmarking and IntelliSense-style autocomplete for shells. | **Stable** — v3.4.8 (Nov 2026); actively maintained. | **Solo Maintainer** — Luis (`lasantosr`). |
| [sshx](https://github.com/ekzhang/sshx) | Fast, end-to-end encrypted collaborative live terminal sharing over the web. | **Active (Pre-1.0 / Beta)** — v0.4.1 (Feb 2025); commits through Sep 2026. | **Solo Maintainer** — Eric Zhang. |
| [rustutils/tmux-rs](https://github.com/rustutils/tmux-rs) | Rust port of the `tmux` terminal multiplexer (under `rustutils`). | **Early Dev / Experimental** — v0.4.0 (Nov 2026); active commits through Dec 2026. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |

---

## File Navigation, Listing & Management

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [zoxide](https://github.com/ajeetdsouza/zoxide) | Smarter `cd` replacement that remembers and ranks frequently visited directories across all major shells. | **Stable** — v0.11.0 (Dec 2026); mature and actively maintained. | **Solo Maintainer** — Ajeet D'Souza with community contributors. |
| [fd](https://github.com/sharkdp/fd) | Fast, user-friendly alternative to `find` with smart defaults and `.gitignore` awareness. | **Stable** — v10.5.2 (Nov 2026); mature and actively maintained. | **Small Volunteer Group** — Created by David Peter (`sharkdp`); maintained with community co-maintainers. |
| [eza](https://github.com/eza-community/eza) | Modern, actively maintained replacement for `ls` (community fork of the unmaintained `exa`) with Git status and tree view. | **Stable** — v0.23.5 (Jul 2026); widely adopted community replacement for `exa`. | **Small Volunteer Group** — `eza-community` volunteer team. |
| [lsd](https://github.com/lsd-rs/lsd) | Next-generation `ls` replacement with icons, colors, and tree formatting (moved from `Peltoche/lsd`). | **Stable** — v1.2.0 (Oct 2025); commits through Aug 2026. | **Small Volunteer Group** — `lsd-rs` volunteer team. |
| [Yazi](https://github.com/sxyazi/yazi) | Async I/O terminal file manager with rich previews, image rendering, and Lua plugin ecosystem. | **Stable** — v26.9.1 (Sep 2026); very active commits through Dec 2026. | **Solo Maintainer** — `sxyazi` with active community contributors. |
| [broot](https://github.com/Canop/broot) | Interactive directory tree browser, fuzzy file launcher, and file manager for the terminal. | **Stable** — v1.62.0 (Nov 2026); mature and actively maintained. | **Solo Maintainer** — Denys Séguret (`Canop`). |
| [joshuto](https://github.com/kamiyaa/joshuto) | `ranger`-inspired terminal file manager with Vim keybindings. | **Active (Pre-1.0 / Beta)** — v0.9.9 prerelease (May 2025); commits through Oct 2026. | **Solo Maintainer** — `kamiyaa` with community contributors. |
| [xplr](https://github.com/sayanarijit/xplr) | Hackable, minimal, Lua-configurable TUI file explorer. | **Stable** — v1.2.2 (Oct 2026); actively maintained. | **Solo Maintainer** — Arijit Basu (`sayanarijit`). |
| [felix](https://github.com/kyoheiu/felix) | Lightweight TUI file manager with Vim-like keybindings. | **Outdated / Stale** — v2.16.1 (Apr 2025); no commits since Apr 2025. | **Solo Maintainer** — Kyohei Uto. |
| [fselect](https://github.com/jhspetersson/fselect) | Find files using SQL-like queries over file attributes, hashes, archives, and metadata. | **Stable** — v0.10.5 (Nov 2026); actively maintained. | **Solo Maintainer** — `jhspetersson`. |
| [xcp](https://github.com/tarka/xcp) | Extended `cp` replacement with parallel copying, progress bars, and `.gitignore` filtering. | **Stable** — v0.24.9 (Oct 2026); actively maintained. | **Solo Maintainer** — Steve Smith (`tarka`). |
| [rip](https://github.com/nivekuil/rip) | Safe, ergonomic alternative to `rm` that moves files to a graveyard directory for undoable deletion. | **Abandoned** — v0.13.1 (Feb 2020); no commits since Jan 2021. | **Solo Maintainer** — Kevin Liu. |
| [rnr](https://github.com/ismaelgv/rnr) | CLI tool to batch rename files and directories using regular expressions with undo support. | **Stable** — v0.5.1 (Dec 2025); commits through Oct 2026. | **Solo Maintainer** — Ismael González Valverde. |
| [ouch](https://github.com/ouch-org/ouch) | Unified CLI for compressing and decompressing archives (`.tar`, `.zip`, `.gz`, `.zst`, `.7z`, etc.) without memorizing flags. | **Stable** — v0.8.3 (Sep 2026); actively maintained. | **Small Volunteer Group** — `ouch-org` volunteer maintainers. |
| [fclones](https://github.com/pkolaczk/fclones) | High-performance duplicate file finder and deduplicator supporting hardlinks and reflinks. | **Outdated / Stale** — v0.35.0 (Mar 2025); no commits since Mar 2025. | **Solo Maintainer** — Piotr Kołaczkowski. |

---

## Disk Usage & Filesystem Analysis

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [dust](https://github.com/bootandy/dust) | Intuitive `du` replacement displaying a visual tree of the largest directories and files. | **Stable** — v1.2.8 (Nov 2026); mature and actively maintained. | **Solo Maintainer** — Andy Boot (`bootandy`). |
| [dua](https://github.com/Byron/dua-cli) | Fast parallel disk-usage analyzer with an interactive TUI for deleting unwanted files. | **Stable** — v3.1.0 (Dec 2026); actively maintained. | **Solo Maintainer** — Sebastian Thiel (`Byron`). |
| [dysk](https://github.com/Canop/dysk) | Modern `df` replacement for inspecting mounted filesystems with filtering, sorting, and JSON output. | **Stable** — v3.8.2 (Nov 2026); actively maintained. | **Solo Maintainer** — Denys Séguret (`Canop`). |
| [pdu (parallel-disk-usage)](https://github.com/KSXGitHub/parallel-disk-usage) | Highly parallelized directory tree and disk-usage analyzer with ASCII bar charts. | **Stable** — v0.24.1 (Nov 2026); actively maintained. | **Solo Maintainer** — Khải (`KSXGitHub`). |
| [erdtree](https://github.com/solidiquis/erdtree) | Multi-threaded file-tree visualizer and disk usage analyzer (`et`). | **Outdated / Stale** — v3.1.2 (Jul 2023); no commits since Mar 2024. | **Solo Maintainer** — Benji Nguyen (`solidiquis`). |
| [dutree](https://github.com/nachoparker/dutree) | Colored tree-based filesystem usage analyzer. | **Abandoned** — v0.2.15 (Nov 2019); no commits since May 2021. | **Solo Maintainer** — `nachoparker`. |
| [diskonaut](https://github.com/imsnif/diskonaut) | Interactive treemap-style terminal disk space navigator. | **Abandoned** — v0.11.0 (Sep 2020); no commits since Feb 2022. | **Solo Maintainer** — Aram Drevekenin. |
| [kondo](https://github.com/tbillington/kondo) | Recursively finds and cleans build artifacts (`target/`, `node_modules/`, etc.) across many project types. | **Stable** — v0.9 (Jan 2026); commits through Jan 2026. | **Solo Maintainer** — Trent Billington. |
| [cargo-wipe](https://github.com/mihai-dinculescu/cargo-wipe) | Cargo subcommand to find and delete `target` or `node_modules` directories. | **Maintenance Mode** — v0.4.0 (Nov 2025); low-frequency maintenance. | **Solo Maintainer** — Mihai Dinculescu. |
| [tin-summer](https://github.com/vmchale/tin-summer) | Tool to find build artifacts consuming disk space (`sn`). | **Archived** — Formally archived (last release v1.21.14 in Feb 2021). | **Solo Maintainer** — Vanessa McHale. |
| [legdur](https://hg.sr.ht/~cyplo/legdur) | CLI utility to hash large directory trees and compare snapshots for bit-rot / integrity verification. | **Maintenance Mode** — Small niche utility hosted on SourceHut (`hg.sr.ht`); infrequent updates. | **Solo Maintainer** — Cyryl Płotnicki (`cyplo`). |
| [rustutils/btrfsutils](https://github.com/rustutils/btrfsutils) | Rust reimplementation of Btrfs userspace tools and libraries (mirror of `gitlab.com/rustutils/btrfsutils`). | **Early Dev / Experimental** — v0.13.1 (Nov 2026); started Mar 2026, actively developed. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |

---

## Text Viewing, Search & Manipulation

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [bat](https://github.com/sharkdp/bat) | `cat` clone with syntax highlighting, Git diff markers, line numbers, and automatic paging. | **Stable** — v0.27.0 (Nov 2026); mature and actively maintained. | **Small Volunteer Group** — Created by David Peter (`sharkdp`); maintained with community co-maintainers. |
| [ripgrep](https://github.com/BurntSushi/ripgrep) | Fast recursive regex search tool (`rg`) replacing `grep`, respecting `.gitignore` by default. | **Stable** — v16.0.0 (Nov 2026); gold-standard mature utility. | **Solo Maintainer** — Andrew Gallant (`BurntSushi`). |
| [ripgrep-all](https://github.com/phiresky/ripgrep-all) | Wrapper around `ripgrep` (`rga`) that searches inside PDFs, ebooks, Office docs, archives, and media metadata. | **Stable** — v0.10.10 (Nov 2025); commits through Sep 2026. | **Solo Maintainer** — `phiresky`. |
| [sd](https://github.com/chmln/sd) | Intuitive find-and-replace CLI alternative to `sed` using standard regex syntax. | **Stable** — v1.1.0 (Feb 2026); mature and feature-complete. | **Solo Maintainer** — Gregory (`chmln`) with community PRs. |
| [choose](https://github.com/theryangeary/choose) | Human-friendly, fast alternative to `cut` (and simple `awk` field selection) with Python-like slicing. | **Stable** — v1.3.7 (Aug 2025); commits through Jun 2026. | **Solo Maintainer** — Ryan Geary. |
| [skim](https://github.com/skim-rs/skim) | General-purpose command-line fuzzy finder (`sk`) in Rust, similar to `fzf` (moved from `lotabout/skim`). | **Stable** — v5.9.0 (Oct 2026); very actively maintained under new org. | **Small Volunteer Group** — `skim-rs` volunteer maintainers. |
| [tailspin](https://github.com/bensadeh/tailspin) | Zero-config log file highlighter (`tspin`) that colorizes dates, IPs, URLs, UUIDs, and levels. | **Stable** — v7.0.0 (Jul 2026); active commits through Nov 2026. | **Solo Maintainer** — Ben Sadeh. |
| [inlyne](https://github.com/Inlyne-Project/inlyne) | GPU-powered, browserless GUI viewer for Markdown files (moved from `trimental/inlyne`). | **Active (Pre-1.0 / Beta)** — v0.5.3 (Aug 2026); commits through Nov 2026. | **Small Volunteer Group** — `Inlyne-Project` volunteer contributors. |
| [mdcat](https://github.com/swsnr/mdcat) | Fancy terminal `cat` for Markdown with inline images and links (moved from `lunaryorn/mdcat`). | **Archived** — Formally archived (last release v2.7.1 in Dec 2024; archived 2026). | **Solo Maintainer** — Sebastian Wiesner (`swsnr`). |
| [mdBook](https://github.com/rust-lang/mdBook) | Utility to create searchable HTML books and documentation sites from Markdown files. | **Stable** — v0.5.4 (Jul 2026); actively maintained, used for all official Rust books. | **Foundation / Major Org** — Official Rust Project (`rust-lang`, supported by the Rust Foundation). |
| [ruplacer](https://codeberg.org/your-tools/ruplacer) | Find-and-replace tool for source files with preview and case-preserving substitutions (moved from archived GitHub repo `your-tools/ruplacer`). | **Stable** — v1.0.0 (Nov 2026); actively maintained on Codeberg. | **Solo Maintainer** — Dimitri Merejkowsky (`your-tools`). |
| [rargs](https://github.com/lotabout/rargs) | Combines `xargs` and `awk`-style regex capture groups for batch command execution. | **Abandoned** — v0.3.0 (May 2020); no commits since Aug 2020. | **Solo Maintainer** — Jinzhou Zhang (`lotabout`). |
| [pipr](https://github.com/elkowar/pipr) | Interactive TUI for iteratively writing and previewing complex shell pipelines. | **Maintenance Mode** — Last release v0.0.16 (Nov 2021); occasional commits (May 2026). | **Solo Maintainer** — `elkowar`. |
| [spacer](https://github.com/samwho/spacer) | Inserts visible timestamped separators into streaming command output whenever output pauses. | **Maintenance Mode** — v0.5.0 (Aug 2025); small, focused utility. | **Solo Maintainer** — Sam Rose (`samwho`). |
| [zet](https://github.com/yarrow/zet) | Performs set operations (union, intersection, difference) on lines across files, similar to `uniq`/`comm`. | **Stable** — v2.1.0 (Nov 2026); actively maintained. | **Solo Maintainer** — `yarrow`. |
| [grex](https://github.com/pemistahl/grex) | CLI tool and library that automatically generates regular expressions from example test strings. | **Stable** — v1.4.6 (Nov 2025); commits through Jan 2026. | **Solo Maintainer** — Peter M. Stahl. |
| [heh](https://github.com/ndd7xv/heh) | Terminal UI hex editor ("edit bytes by the nibble"). | **Maintenance Mode** — v0.6.3 (Jan 2026); active early 2026. | **Solo Maintainer** — `ndd7xv`. |
| [teehee](https://github.com/Gskartwii/teehee) | Modal terminal hex editor. | **Abandoned** — v0.2.8 (Jan 2022); no commits since Dec 2022. | **Solo Maintainer** — Aleksi (`Gskartwii`). |
| [tidy](https://github.com/sts10/tidy) | CLI Swiss army knife for combining, filtering, and cleaning word lists. | **Maintenance Mode** — v0.3.24 (Feb 2026). | **Solo Maintainer** — Sam Schlinkert (`sts10`). |
| [rustutils/lesser](https://gitlab.com/rustutils/lesser) | Lightweight Rust pager designed as a drop-in replacement for `less` (part of [rustutils.com](https://rustutils.com/)). | **Early Dev / Experimental** — Actively developed on GitLab under `rustutils`. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |

---

## Data Formats (CSV, JSON & HTML)

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [jaq](https://github.com/01mf02/jaq) | Fast, correctness-focused `jq` clone written in Rust supporting JSON, YAML, TOML, CBOR, and XML. | **Stable** — v3.2.0 (Nov 2026); very actively maintained. | **Solo Maintainer** — Michael Färber (`01mf02`). |
| [jql](https://github.com/yamafaktory/jql) | JSON query language CLI tool with concise selector syntax. | **Stable** — v9.0.5 (Nov 2026); actively maintained. | **Solo Maintainer** — Davy Duperron. |
| [jless](https://github.com/PaulJuliusMartinez/jless) | Interactive command-line JSON and YAML viewer for collapsing, expanding, and searching structured data. | **Outdated / Stale** — v0.9.0 (Jul 2023); no commits since Jun 2024. | **Solo Maintainer** — Paul Julius Martinez. |
| [qsv](https://github.com/dathere/qsv) | Feature-rich, high-speed CSV and tabular data-wrangling toolkit (evolved fork of `xsv`; moved from `jqnatividad/qsv`). | **Stable** — v30.0.0 (Nov 2026); very actively maintained. | **Startup / Commercial** — datHere, Inc. (data infrastructure engineering company). |
| [xan](https://github.com/medialab/xan) | Fast CSV command-line processor ("the CSV magician") with aggregation, joins, plotting, and expression language. | **Active (Pre-1.0 / Beta)** — v0.61.0 (Sep 2026); active commits through Dec 2026. | **Foundation / Major Org** — Sciences Po médialab (academic interdisciplinary research lab). |
| [csvlens](https://github.com/YS-L/csvlens) | Interactive `less`-like terminal viewer for exploring and filtering CSV files. | **Stable** — v0.15.1 (Jan 2026); commits through Jul 2026. | **Solo Maintainer** — Yung Siang Liau. |
| [xsv](https://github.com/BurntSushi/xsv) | Fast CSV command-line toolkit (historical predecessor to `qsv` and `xan`). | **Archived** — Formally archived (last release v0.13.0 in May 2018; use `qsv` or `xan` instead). | **Solo Maintainer** — Andrew Gallant (`BurntSushi`). |
| [htmlq](https://github.com/mgdm/htmlq) | Like `jq` for HTML: extracts text, attributes, or fragments using CSS selectors. | **Maintenance Mode** — Last release v0.4.0 (Jan 2022); minor commits through May 2026. | **Solo Maintainer** — Michael Maclean (`mgdm`). |

---

## System Monitoring & Core Linux Utilities

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [uutils/coreutils](https://github.com/uutils/coreutils) | Cross-platform, memory-safe Rust reimplementation of GNU `coreutils` (`ls`, `cp`, `mv`, `rm`, `cat`, etc.). | **Stable** — v0.13.0 (Nov 2026); audited by Zellic and shipped as default coreutils in Ubuntu 25.10–26.10. | **Community (Corporate-Sponsored)** — `uutils` volunteer community with major adoption, funding, and engineering support from Canonical. |
| [bottom](https://github.com/ClementTsang/bottom) | Cross-platform graphical terminal process and system monitor (`btm`), an alternative to `top`/`htop`. | **Stable** — v0.15.0 (Nov 2026); mature and actively maintained. | **Solo Maintainer** — Clement Tsang with community contributors. |
| [procs](https://github.com/dalance/procs) | Modern `ps` replacement with colorized output, tree view, search, and container/port inspection. | **Stable** — v0.14.12 (Jun 2026); commits through Nov 2026. | **Solo Maintainer** — Naoya Hatta (`dalance`). |
| [macchina](https://github.com/Macchina-CLI/macchina) | Fast, minimal, customizable system information fetcher (alternative to `neofetch`). | **Outdated / Stale** — v6.4.0 (Nov 2024); no commits since Mar 2025. | **Small Volunteer Group** — `Macchina-CLI` volunteer team. |
| [rustutils/linuxutils](https://github.com/rustutils/linuxutils) | Rust reimplementation of `util-linux` administration tools (`dmesg`, `lscpu`, `findmnt`, `unshare`, etc.). | **Early Dev / Experimental** — v0.2.0 (Nov 2026); started May 2026, actively developed. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |
| [rustutils/procutils](https://gitlab.com/rustutils/procutils) | Rust reimplementation of `procps-ng` / `psmisc` utilities (`ps`, `top`, `kill`, `pgrep`, `free`, `uptime`, `pstree`). | **Early Dev / Experimental** — Actively developed on GitLab under [rustutils.com](https://rustutils.com/). | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |
| [rustutils/stracers](https://gitlab.com/rustutils/stracers) | Linux system call and signal tracer inspired by `strace` (part of [rustutils.com](https://rustutils.com/)). | **Early Dev / Experimental** — Actively developed on GitLab under `rustutils`. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |
| [rustutils/sshutils](https://github.com/rustutils/sshutils) | OpenSSH-compatible command-line utilities written in Rust. | **Early Dev / Experimental** — Created Nov 2026; no releases yet. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |

---

## Networking, Web & Servers

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [Servo](https://servo.org/) | Independent, parallel, memory-safe web rendering engine and embeddable WebView written in Rust ([`servo/servo`](https://github.com/servo/servo)). | **Active (Pre-1.0 / Beta)** — v0.8.0 (Nov 2026); revitalized with high velocity, focused on embeddable WebView rather than a full consumer browser. | **Foundation / Major Org** — Hosted by Linux Foundation Europe; engineering led by Igalia (backed by Europe's Sovereign Tech Fund). |
| [Ferron](https://ferron.sh/) | High-performance, memory-safe web server and reverse proxy with automatic TLS, HTTP/2, FastCGI, and built-in debugging ([`ferronweb/ferron`](https://github.com/ferronweb/ferron)). | **Stable** — v2.8.1 (Jun 2026; v3 RCs in progress); active commits through Nov 2026. | **Solo Maintainer** — Led by Dorian Niemiec under the `ferronweb` org. |
| [miniserve](https://github.com/svenstaro/miniserve) | Single-binary CLI tool to quickly serve files and directories over HTTP (alternative to `python -m http.server`). | **Stable** — v0.35.0 (Apr 2026); active commits through Dec 2026. | **Solo Maintainer** — Sven-Hendrik Haase (`svenstaro`) with community contributors. |
| [lychee](https://github.com/lycheeverse/lychee) | Fast, async, stream-based link checker for Markdown, HTML, websites, and local files. | **Stable** — v0.24.2 (May 2026); active commits through Nov 2026. | **Small Volunteer Group** — `lycheeverse` community org. |
| [hyperlink](https://github.com/untitaker/hyperlink) | Fast static-file link checker tailored for CI pipelines. | **Stable** — v0.3.2 (Jun 2026); commits through Jul 2026. | **Solo Maintainer** — Markus Unterwaditzer (`untitaker`). |
| [xh](https://github.com/ducaale/xh) | Friendly, fast CLI for sending HTTP requests (compatible with HTTPie syntax). | **Stable** — v0.26.3 (Oct 2026); actively maintained. | **Small Volunteer Group** — Led by Mohamed Daahir (`ducaale`) with community co-maintainers. |
| [gping](https://github.com/orf/gping) | Ping utility (and command execution timer) with a real-time terminal graph. | **Stable** — v1.21.0 (Aug 2026); active commits through Dec 2026. | **Solo Maintainer** — Tom Forbes (`orf`). |
| [bandwhich](https://github.com/imsnif/bandwhich) | Terminal bandwidth utilization monitor displaying traffic by process, connection, and remote host. | **Maintenance Mode** — v0.23.1 (Oct 2024); occasional commits through May 2026. | **Small Volunteer Group** — Created by Aram Drevekenin; community-maintained. |
| [RustScan](https://github.com/bee-san/RustScan) | Fast modern port scanner that feeds discovered open ports into Nmap (moved from `RustScan/RustScan`). | **Stable** — v2.4.1 (Feb 2025); active commits through Nov 2026. | **Small Volunteer Group** — Led by Autumn (`bee-san`) with community contributors. |
| [dog](https://github.com/ogham/dog) | Modern command-line DNS client replacing `dig` with colored output and DoH/DoT support. | **Abandoned** — v0.1.0 (Nov 2020); no commits since Oct 2021 (consider forks like `doge` or `doggo` in Go). | **Solo Maintainer** — Benjamin Sago (`ogham`). |
| [monolith](https://github.com/Y2Z/monolith) | CLI/GUI tool and library for bundling complete web pages (CSS, images, assets) into a single standalone HTML file. | **Stable** — v2.12.0 (Nov 2026); actively maintained. | **Small Volunteer Group** — `Y2Z` volunteer team. |
| [ffsend](https://github.com/timvisee/ffsend) | CLI client for securely sharing encrypted files via Send (Firefox Send community instances). | **Maintenance Mode** — v0.2.77 (Feb 2025); last commit Nov 2025 (note: official Mozilla Firefox Send was discontinued; requires self-hosted/community Send). | **Solo Maintainer** — Tim Visée. |
| [tiny](https://github.com/osa1/tiny) | Lightweight terminal IRC client. | **Maintenance Mode** — v0.13.0 (Dec 2024); occasional commits through Mar 2026. | **Solo Maintainer** — Ömer Sinan Ağacan (`osa1`). |
| [Himalaya](https://github.com/pimalaya/himalaya) | Scriptable CLI email client supporting IMAP, SMTP, Maildir, and Notmuch (moved from `soywod/himalaya`). | **Stable** — v3.0.0 (Nov 2026); actively maintained. | **Small Volunteer Group** — `pimalaya` volunteer org led by Clément Douin (`soywod`). |
| [rustutils/netutils](https://gitlab.com/rustutils/netutils) | Rust reimplementation of Linux `iproute2` network utilities (`ip`, `ss`, `tc`, `bridge`) under [rustutils.com](https://rustutils.com/). | **Early Dev / Experimental** — Actively developed on GitLab under `rustutils`. | **Solo Maintainer** — Patrick Elsen (`xfbs`) under the `rustutils` project. |

---

## Task Runners, Process Managers & Version Managers

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [just](https://github.com/casey/just) | Cross-platform command runner (`justfile`) serving as a cleaner, modern alternative to `make` for project tasks. | **Stable** — v1.59.0 (Oct 2026); mature and very actively maintained. | **Solo Maintainer** — Casey Rodarmor with community contributors. |
| [mise](https://github.com/jdx/mise) | Polyglot dev tool version manager (replacing `asdf`/`nvm`/`pyenv`), environment variable manager, and task runner. | **Stable** — v2026.12.2 (Dec 2026); extremely active development. | **Solo Maintainer** — Jeff Dickey (`jdx`) with a large contributor community. |
| [watchexec](https://github.com/watchexec/watchexec) | Executes arbitrary commands whenever watched files change. | **Stable** — v2.8.0 (Oct 2026); actively maintained. | **Small Volunteer Group** — `watchexec` org led by Félix Saparelli. |
| [Pueue](https://github.com/Nukesor/pueue) | Command-line daemon and task queue for managing sequential and parallel long-running shell jobs. | **Stable** — v4.0.5 (Nov 2026); mature and actively maintained. | **Solo Maintainer** — Arne Christian Beer (`Nukesor`). |
| [dekit (formerly mprocs)](https://github.com/pvolok/dekit) | Client-server process manager and TUI for running multiple dev/prod commands in parallel (renamed from `pvolok/mprocs`; supports `dekit mprocs` compatibility). | **Active (Pre-1.0 / Beta)** — v0.11.0 (Dec 2026); actively evolving after rename from `mprocs`. | **Solo Maintainer** — Pavel Volokitin (`pvolok`). |
| [topgrade](https://github.com/topgrade-rs/topgrade) | Meta-updater that detects and upgrades system packages, language toolchains, and CLI tools in one command. | **Stable** — v17.17.0 (Nov 2026); very actively maintained. | **Small Volunteer Group** — `topgrade-rs` community maintainers. |
| [juliaup](https://github.com/JuliaLang/juliaup) | Official cross-platform installer and version manager for the Julia programming language. | **Stable** — v1.24.0 (Oct 2026); actively maintained. | **Foundation / Major Org** — JuliaLang organization (supported by NumFOCUS / JuliaHub). |
| [frum](https://github.com/TaKO8Ki/frum) | Ruby version manager written in Rust. | **Abandoned** — v0.1.2 (Nov 2021); no commits since Nov 2021 (consider `mise` instead). | **Solo Maintainer** — Takayuki Maeda (`TaKO8Ki`). |

---

## Rust Toolchain, Auditing & Development Tools

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [Cargo](https://doc.rust-lang.org/cargo/) | Official Rust package manager, build system, and workspace orchestrator ([`rust-lang/cargo`](https://github.com/rust-lang/cargo)). | **Stable** — Ships with every 6-week Rust release; continuously maintained. | **Foundation / Major Org** — Official Rust Project (`rust-lang`, supported by the Rust Foundation). |
| [rustfmt](https://github.com/rust-lang/rustfmt) | Official Rust source code formatter enforcing consistent style. | **Stable** — Ships with every Rust toolchain release; continuously maintained. | **Foundation / Major Org** — Official Rust Project (`rust-lang`, supported by the Rust Foundation). |
| [Clippy](https://github.com/rust-lang/rust-clippy) | Official Rust linter catching common mistakes, bugs, and non-idiomatic code. | **Stable** — Ships with every Rust toolchain release; continuously maintained. | **Foundation / Major Org** — Official Rust Project (`rust-lang`, supported by the Rust Foundation). |
| [docs.rs (Offline Downloads)](https://docs.rs/about/download) | Official `rustdoc` documentation hosting service for crates.io, including ZIP archive downloads for offline readers like Dash/Zeal ([`rust-lang/docs.rs`](https://github.com/rust-lang/docs.rs)). | **Stable** — Continuously operated and maintained. | **Foundation / Major Org** — Official Rust Project (`rust-lang`, infrastructure supported by the Rust Foundation). |
| [bacon](https://github.com/Canop/bacon) | Background Rust code checker TUI that automatically re-runs `cargo check`, `clippy`, or tests on file save. | **Stable** — v3.26.0 (Sep 2026); actively maintained (popular successor to `cargo-watch`). | **Solo Maintainer** — Denys Séguret (`Canop`). |
| [cargo-audit](https://github.com/RustSec/rustsec/tree/main/cargo-audit) | Audits `Cargo.lock` against the RustSec Advisory Database for known security vulnerabilities and yanked crates. | **Stable** — v0.23.0 (Nov 2026); actively maintained. | **Small Volunteer Group** — RustSec / Rust Secure Code Working Group. |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | Cargo plugin for linting dependency graphs against license, security advisory, duplicate version, and source policies. | **Stable** — v0.22.3 (Dec 2026); actively maintained. | **Large Corporate** — Embark Studios (Nexon subsidiary) with Rust community contributors. |
| [cargo-about](https://github.com/EmbarkStudios/cargo-about) | Cargo plugin that generates attribution and license listings for all crate dependencies. | **Stable** — v0.9.3 (Oct 2026); actively maintained. | **Large Corporate** — Embark Studios (Nexon subsidiary) with Rust community contributors. |
| [cargo-binstall](https://github.com/cargo-bins/cargo-binstall) | Installs prebuilt Rust CLI binaries instead of compiling from source via `cargo install`. | **Stable** — v1.29.0 (Nov 2026); actively maintained. | **Small Volunteer Group** — `cargo-bins` community organization. |
| [cargo-dist](https://github.com/axodotdev/cargo-dist) | Automated release packaging and installer generator (`dist`) for Rust and polyglot CLI applications. | **Active (Pre-1.0 / Beta)** — v0.34.0 (Nov 2026); actively maintained. | **Startup / Commercial** — Axo Developer Co. (`axodotdev`) with community contributors. |
| [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) | Linter that detects accidental breaking public API (SemVer) changes in Rust library crates. | **Stable** — v0.52.0 (Dec 2026); very actively maintained. | **Solo Maintainer** — Led by Predrag Gruevski (`obi1kenobi`) with grant/community support. |
| [cargo-mutants](https://github.com/sourcefrog/cargo-mutants) | Mutation testing tool that injects small bugs into Rust code to verify test suite effectiveness. | **Stable** — v27.1.0 (Jun 2026); commits through Oct 2026. | **Solo Maintainer** — Martin Pool (`sourcefrog`). |
| [cargo-geiger](https://github.com/geiger-rs/cargo-geiger) | Reports usage of `unsafe` Rust code across a crate and its dependency tree (moved from `rust-secure-code/cargo-geiger`). | **Stable** — v0.14.0 (Oct 2026); actively maintained. | **Small Volunteer Group** — `geiger-rs` volunteer maintainers. |
| [cargo-crev](https://github.com/crev-dev/cargo-crev) | Cryptographically verifiable, distributed peer code review system for Cargo dependencies. | **Maintenance Mode** — v0.27.1 (Apr 2026); commits through Nov 2026 (note: `cargo-vet` is more widely adopted in enterprise Rust). | **Small Volunteer Group** — `crev-dev` volunteer community. |
| [cargo-update](https://github.com/nabijaczleweli/cargo-update) | Cargo subcommand (`cargo install-update`) that checks for and updates executables installed via `cargo install`. | **Stable** — v22.1.1 (Jul 2026); commits through Nov 2026. | **Solo Maintainer** — `nabijaczleweli`. |
| [cargo-show-asm](https://github.com/pacak/cargo-show-asm) | Displays generated assembly, LLVM-IR, and MIR for Rust functions. | **Stable** — Active commits through Nov 2026 (published on crates.io; no GitHub Releases). | **Solo Maintainer** — `pacak`. |
| [cargo-cache](https://github.com/matthiaskrgr/cargo-cache) | Inspects and prunes cached crates, binaries, and git checkouts under `~/.cargo`. | **Abandoned** — Last commit Jun 2023; Cargo now includes built-in garbage collection (`cargo-cache` is largely superseded). | **Solo Maintainer** — Matthias Krüger. |
| [cargo-watch](https://github.com/watchexec/cargo-watch) | Watched Cargo project sources and re-ran Cargo commands on change. | **Archived** — Formally archived (Oct 2024, v8.5.3); authors recommend `watchexec` or `bacon` instead. | **Small Volunteer Group** — `watchexec` organization. |
| [Kani](https://github.com/model-checking/kani) | Bit-precise bounded model checker for formally verifying memory safety, panics, and assertions in Rust code. | **Active (Pre-1.0 / Beta)** — v0.68.0 (Sep 2026); very active commits through Nov 2026, used on Rust stdlib and AWS infrastructure. | **Large Corporate** — Amazon Web Services (AWS). |
| [Aeneas](https://github.com/AeneasVerif/aeneas) | Translates safe Rust to pure Lean 4 functions, so that you can prove theorems about them. Refer to [Formal verification](formal-verification.md). | **Active (Pre-1.0 / Beta)** — Nightly builds only, no versioned release (nightly of 2026-12-10); actively developed. | Not checked — `AeneasVerif` organization. |
| [Charon](https://github.com/AeneasVerif/charon) | Extracts the MIR of a Rust crate to LLBC, the input of Aeneas. It needs its own Rust nightly. | **Active (Pre-1.0 / Beta)** — Nightly builds only, no versioned release (nightly of 2026-12-10). | Not checked — `AeneasVerif` organization. |
| [Lean 4](https://github.com/leanprover/lean4) | Proof assistant and programming language. The Lean kernel checks the proofs of a verified core. | **Stable** — Toolchain `v4.36.0` is the version that Aeneas pins on 2026-12-10. | Not checked — `leanprover` organization. |
| [hax](https://github.com/cryspen/hax) | Translates Rust to proof assistants (`cargo hax into lean`). Its README recommends the Charon and Aeneas route for Lean. | **Active (Pre-1.0 / Beta)** — `cargo-hax` v0.5.0 (Nov 2026). A third-party report claims gaps in its verification; refer to [Formal verification](formal-verification.md). | Not checked — `cryspen` organization. |
| [Verus](https://github.com/verus-lang/verus) | Proves that executable Rust meets its specifications. It uses an SMT solver. | **Active (Pre-1.0 / Beta)** — Release `0.2026.12.06` (Dec 2026); the README says that features can be broken. | Not checked — `verus-lang` organization. |
| [Creusot](https://github.com/creusot-rs/creusot) | Deductive verifier. It translates Rust to Coma (Why3) and proves no panics, no overflow, and user specifications. | **Active (Pre-1.0 / Beta)** — v0.16.0 (Dec 2026). | Not checked — `creusot-rs` organization. |

---

## Python, Profiling, Security & Code Analysis

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [uv](https://github.com/astral-sh/uv) | Extremely fast Python package, virtual environment, Python runtime, and project manager. | **Active (Pre-1.0 / Beta)** — v0.13.12 (Dec 2026); production-ubiquitous with daily/weekly releases. | **Large Corporate** — Astral (acquired by OpenAI in March 2026; remains open source). |
| [Ruff](https://github.com/astral-sh/ruff) | Extremely fast Python linter and code formatter written in Rust (moved from `charliermarsh/ruff`). | **Active (Pre-1.0 / Beta)** — v0.17.6 (Nov 2026); production-ubiquitous with frequent releases. | **Large Corporate** — Astral (acquired by OpenAI in March 2026; remains open source). |
| [RustPython](https://github.com/RustPython/RustPython) | Python 3 interpreter written in Rust, usable as an embeddable scripting engine or WebAssembly target. | **Active (Pre-1.0 / Beta)** — Nightly/pre-releases (Nov 2026); targets CPython ≥ 3.15 compatibility, still working toward full CPython parity. | **Small Volunteer Group** — `RustPython` open-source volunteer community. |
| [hyperfine](https://github.com/sharkdp/hyperfine) | Statistical command-line benchmarking tool with warmup runs, outlier detection, and export formats. | **Stable** — v2.0.0 (Oct 2026); mature and actively maintained. | **Solo Maintainer** — David Peter (`sharkdp`) with community contributors. |
| [tokei](https://github.com/XAMPPRocky/tokei) | Fast source-code statistics tool that counts lines of code, comments, and blanks across 150+ languages. | **Stable** — v15.0.0 (Sep 2026); mature and actively maintained. | **Solo Maintainer** — `XAMPPRocky` with community contributors. |
| [samply](https://github.com/mstange/samply) | Command-line sampling profiler for Linux, macOS, and Windows that opens profiles in the Firefox Profiler UI. | **Active (Pre-1.0 / Beta)** — v0.13.1 (Feb 2025); active commits through Nov 2026. | **Solo Maintainer** — Markus Stange. |
| [counts](https://github.com/nnethercote/counts) | Lightweight CLI tool for ad-hoc frequency profiling and counting occurrences in streams. | **Stable** — v1.0.7 (Apr 2026); small, focused utility. | **Solo Maintainer** — Nicholas Nethercote. |
| [ripsecrets](https://github.com/sirwart/ripsecrets) | Pre-commit CLI scanner to detect leaked API keys and secrets before committing to Git. | **Maintenance Mode** — v0.1.11 (May 2025); last commit Nov 2025. | **Solo Maintainer** — Brian Smith (`sirwart`). |
| [lemmeknow](https://github.com/swanandx/lemmeknow) | Identifies mysterious strings, hashes, encodings, and artifacts from packets or source text. | **Outdated / Stale** — v0.8.0 (May 2023); no commits since Feb 2024. | **Solo Maintainer** — Swanand Mulay. |
| [models](https://github.com/reyamira/models) | TUI and CLI for browsing AI models, benchmarks, coding agents, and provider statuses (moved from `arimxyer/models`). | **Active (Pre-1.0 / Beta)** — v0.14.1 (Aug 2026); active commits through Dec 2026. | **Small Volunteer Group** — `reyamira`. |

---

## Documentation, Calculators & Everyday Utilities

| Tool | Description | Status | Maintainer / Organization |
| --- | --- | --- | --- |
| [tealdeer](https://github.com/tealdeer-rs/tealdeer) | Fast Rust client for `tldr` community command-line cheat sheets (moved from `dbrgn/tealdeer`). | **Stable** — v1.9.1 (Oct 2026); mature and actively maintained. | **Small Volunteer Group** — `tealdeer-rs` volunteer maintainers. |
| [fend](https://github.com/printfn/fend) | Arbitrary-precision, unit-aware calculator supporting currency conversions, dates, and math expressions. | **Stable** — v1.5.9 (Oct 2026); actively maintained. | **Solo Maintainer** — `printfn`. |
| [Numbat](https://github.com/sharkdp/numbat) | Statically typed scientific calculation language and CLI with first-class physical dimensions and units. | **Stable** — v1.24.0 (Aug 2026); active commits through Oct 2026. | **Solo Maintainer** — David Peter (`sharkdp`). |
| [Kalker](https://github.com/PaddiM8/kalker) | Scientific CLI calculator supporting variables, functions, complex numbers, derivatives, and integrals. | **Stable** — v2.2.3 (Jul 2026); active commits through Nov 2026. | **Solo Maintainer** — `PaddiM8`. |
| [eva](https://github.com/oppiliappan/eva) | Simple command-line calculator REPL similar to `bc(1)` (moved from `nerdypepper/eva`). | **Maintenance Mode** — Last release v0.3.1 (Nov 2022); last commit Jul 2025. | **Solo Maintainer** — `oppiliappan`. |
| [pastel](https://github.com/sharkdp/pastel) | CLI tool to generate, inspect, convert, and manipulate colors across color spaces. | **Stable** — v0.12.0 (Feb 2026); commits through Mar 2026. | **Solo Maintainer** — David Peter (`sharkdp`). |
| [gifski](https://github.com/ImageOptim/gifski) | High-quality GIF encoder using cross-frame palettes and `libimagequant`. | **Stable** — v1.34.0 (Jul 2025); commits through Jun 2026. | **Solo Maintainer** — Kornel Lesiński (`ImageOptim`). |
| [bartib](https://github.com/nikolassv/bartib) | Plain-text command-line time tracker for logging work activities and reports. | **Maintenance Mode** — v1.1.0 (Feb 2024); commits through Mar 2026. | **Solo Maintainer** — Nikolas Schmidt-Voigt. |
| [phraze](https://github.com/sts10/phraze) | CLI tool for generating Diceware-style random passphrases. | **Stable** — v0.3.28 (Aug 2026); actively maintained. | **Solo Maintainer** — Sam Schlinkert (`sts10`). |
| [vocage](https://codeberg.org/proycon/vocage) | Minimalist spaced-repetition vocabulary flashcard trainer for the terminal (moved from archived GitHub repo `proycon/vocage`). | **Maintenance Mode** — v1.1.0; moved from GitHub to Codeberg (commits through Sep 2026). | **Solo Maintainer** — Maarten van Gompel (`proycon`). |
