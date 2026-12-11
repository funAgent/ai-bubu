<div align="center">

# AIbubu

**A coding step counter for the AI era**

Monitor your AI coding tool activity, turn it into step counts, and drive a desktop pet to walk.

[Website](https://aibubu.app) · [中文](./README_CN.md) · [![Release](https://img.shields.io/github/v/release/funAgent/ai-bubu?style=flat-square)](https://github.com/funAgent/ai-bubu/releases)
[![License](https://img.shields.io/github/license/funAgent/ai-bubu?style=flat-square)](./LICENSE)
[![Stars](https://img.shields.io/github/stars/funAgent/ai-bubu?style=flat-square)](https://github.com/funAgent/ai-bubu/stargazers)
[![Downloads](https://img.shields.io/github/downloads/funAgent/ai-bubu/total?style=flat-square)](https://github.com/funAgent/ai-bubu/releases)

https://github.com/user-attachments/assets/2b42508f-95e7-4a6b-b0eb-02efa23425c5

</div>

---

## What is it?

AIbubu is a desktop pet app that monitors your usage of AI coding tools — Cursor, Claude Code, Codex CLI, OpenCode, Trae, Gemini CLI, OpenClaw, Antigravity, Cursor CLI, Antigravity CLI, Pi, and more — and quantifies your "coding activity" into steps: the more active you are, the faster your pet runs. <img src="packages/site/public/pet/together.gif" width="48" />

- **Idle** — you're slacking off
- **Walk** — you're coding at a gentle pace
- **Run** — you and AI are in great sync
- **Sprint** — you're on fire

|                            Idle                            |                            Walk                            |                            Run                            |                            Sprint                            |
| :--------------------------------------------------------: | :--------------------------------------------------------: | :-------------------------------------------------------: | :----------------------------------------------------------: |
| <img src="packages/site/public/pet/idle.gif" width="48" /> | <img src="packages/site/public/pet/walk.gif" width="48" /> | <img src="packages/site/public/pet/run.gif" width="48" /> | <img src="packages/site/public/pet/sprint.gif" width="48" /> |

## Features

### AI Tool Activity Monitoring

AIbubu monitors your AI coding tools in real-time through a pluggable adapter system — no hooks to install, no config to change. It reads existing local data (databases, logs, process info) passively.

- **Cursor** — polls the local SQLite database (`state.vscdb`), maps Composer statuses like `generating` / `streaming` to high activity
- **Cursor CLI** — watches the CLI-specific state file `~/.cursor/agent-cli-state.json`
- **Claude Code** — parses JSONL session logs under `~/.claude/projects/`
- **Codex CLI** — parses `rollout-*.jsonl` session logs
- **OpenCode** — parses JSONL session logs under `~/.local/state/opencode/`
- **Trae** — monitors process CPU usage
- **Gemini CLI** — file-mtime monitoring under `~/.gemini/` (kept for existing users; upstream has retired the CLI)
- **OpenClaw** — file-mtime monitoring of agent session directories under `~/.openclaw/`
- **Antigravity** — file-mtime monitoring of the IDE's global storage (encrypted store, mtime as the activity signal)
- **Antigravity CLI** — file-mtime monitoring under `~/.gemini/antigravity-cli/`, plus the `agy` process as fallback
- **Pi Coding Agent** — file-mtime monitoring under `~/.pi/`
- **Process fallback** — when the primary adapter finds nothing, each provider can fall back to process-level CPU detection automatically
- **Multi-tool boost** — using multiple AI tools simultaneously accelerates your pet's progression (2 tools ×1.8, 3+ tools ×2.5 speed multiplier)
- **Extensible** — add support for any tool by writing a TOML config file; 5 adapter types available (`sqlite` / `jsonl` / `process` / `file_mtime` / `vscode_ext`)

### Movement & Mood

**Movement** — your pet's speed reflects how long you've been actively coding:

| State  | Condition    | Score  |
| :----: | :----------- | :----- |
|  Idle  | No activity  | 0      |
|  Walk  | Active < 60s | 25–49  |
|  Run   | Active 60s+  | 50–74  |
| Sprint | Active 180s+ | 75–100 |

A **45-second cooldown bridge** keeps the pet moving during brief gaps between agent tool calls, so your coding flow feels continuous.

**Mood** — visual effects layer on top of movement:

| Mood       | Trigger                       | Visual Effect                                |
| :--------- | :---------------------------- | :------------------------------------------- |
| Sleepy 💤  | Idle for 10 minutes           | Drifting "zzz" letters + breathing + dimming |
| Excited 🔥 | Sprint or activity score ≥ 90 | Speed smoke puffs + shake + glow             |
| Normal     | Default                       | No effects                                   |

### Pet Interaction

- **Single click** — pat reaction with floating ❤️ 💕 particles
- **Double click** — poke reaction with ❗ ❓ particles
- **Hold & drag** — grab the pet and drag it anywhere on screen (150ms hold threshold to distinguish from clicks)
- **Right-click** — open the social panel
- **Hover tooltip** — "Hold to drag" / "Click to interact · Right-click for menu"

### Realtime Reactions

Edge-triggered reactions layered on top of movement — the pet responds to what your AI tools are doing right now:

|  Event   | Trigger                                         | Reaction                                                    |
| :------: | :---------------------------------------------- | :---------------------------------------------------------- |
| 🚀 Start | First tool becomes active                       | Attention bounce                                            |
| ⚡ Multi | 2+ tools working in parallel                    | Busy jiggle (×2 speed boost)                                |
| 🎉 Done  | All tools quiet after 30s+ of work              | Celebration jump                                            |
|  💤 Sit  | 50 min of continuous work (5-min gaps forgiven) | Drowsy sway + optional system notification (off by default) |

Each event has its own cooldown (15s / 30s / 120s / 30min) and priority ordering; skins can define dedicated sprite frames for the reactions via optional `react_*` animation keys.

### Health Loop

Your pet's energy mirrors your work/rest rhythm — you rest, it rests:

- **Activity drains energy** (−5 per 1000 steps, never below 10 so it never collapses)
- **A real break recovers it** — 25+ minutes of continuous idle earns +10 every 5 minutes
- **Low energy makes the idle pet drowsy early** (normal ≥70 / sleepy 30–70 / tired <30) via the mood system
- **Sedentary nudge** — the 50-minute `sit` reaction can also fire a system notification, off by default, enabled in settings; permission-denied silently falls back to animation only

### Step Counter & Insights

- **Daily steps** — each monitor tick adds `⌊score / 10⌋` steps based on your current activity score
- **90-day history** — stored locally, rolls over at local midnight
- **Insights dashboard**:
  - 7-day and 30-day trend charts
  - 24-hour activity heatmap
  - AI tool usage breakdown (active minutes per provider)
  - Consecutive active days streak

### Skin System

8 built-in skins with custom import support:

|                              Vita                               |                              Tard                               |                              Mort                               |                              Doux                               |                              Boy                               |                              Dinosaur                               |                              Glube                               |                              Line                               |
| :-------------------------------------------------------------: | :-------------------------------------------------------------: | :-------------------------------------------------------------: | :-------------------------------------------------------------: | :------------------------------------------------------------: | :-----------------------------------------------------------------: | :--------------------------------------------------------------: | :-------------------------------------------------------------: |
| <img src="packages/app/public/skins/vita/pet.png" width="48" /> | <img src="packages/app/public/skins/tard/pet.png" width="48" /> | <img src="packages/app/public/skins/mort/pet.png" width="48" /> | <img src="packages/app/public/skins/doux/pet.png" width="48" /> | <img src="packages/app/public/skins/boy/pet.png" width="48" /> | <img src="packages/app/public/skins/dinosaur/pet.png" width="48" /> | <img src="packages/app/public/skins/glube/pet.png" width="48" /> | <img src="packages/app/public/skins/line/pet.png" width="48" /> |

- **Custom import** — import from folder or ZIP archive
- **Multiple formats** — Sprite Sheet (PNG), Lottie, GIF, APNG
- **4 required animation states** — idle / walk / run / sprint, each with configurable frame rate, frame count, and start frame
- **Downloadable template** — built-in example with creation guide

### LAN Social <img src="packages/site/public/pet/together.gif" width="48" />

- **Auto-discovery** — UDP broadcast on port 23456, finds teammates on the same network automatically
- **Leaderboard** — ranked by daily step count
- **5-second heartbeat** — syncs nickname, steps, activity score, movement state, and skin in real-time
- **Pet escort** — online teammates appear as miniature pets walking alongside yours
- **Privacy-first** — LAN-only, no server, no account required

### System

- **Transparent window** — frameless, transparent background, always on top, hidden from taskbar
- **macOS fullscreen overlay** — optionally keep the pet visible over fullscreen apps (NSPanel)
- **System tray** — show/hide pet, leaderboard, quit; tray icon updates with live pet sprite frames
- **Launch at login** — auto-start on macOS / Windows / Linux
- **Auto-update** — checks GitHub Releases for new versions, download and install in-app
- **Bilingual UI** — Chinese / English, auto-detects system language
- **Theme** — Light / Dark / System
- **Privacy** — all data stored locally, nothing uploaded to any server
- **Cross-platform** — macOS 14+, Windows, Linux (AppImage / deb)

## Screenshots

|                                 Today                                  |                              Leaderboard                              |
| :--------------------------------------------------------------------: | :-------------------------------------------------------------------: |
| <img src="packages/site/public/screenshot/today_en.jpg" width="280" /> | <img src="packages/site/public/screenshot/rank_en.jpg" width="280" /> |

|                                Skins                                 |                                 Settings                                 |                                 About                                  |
| :------------------------------------------------------------------: | :----------------------------------------------------------------------: | :--------------------------------------------------------------------: |
| <img src="packages/site/public/screenshot/pet_en.jpg" width="280" /> | <img src="packages/site/public/screenshot/setting_en.jpg" width="280" /> | <img src="packages/site/public/screenshot/about_en.jpg" width="280" /> |

## Installation

### macOS

Download the latest `.dmg` from [Releases](https://github.com/funAgent/ai-bubu/releases).

> Requires macOS 14.0+

### Windows

Download the latest `.msi` from [Releases](https://github.com/funAgent/ai-bubu/releases).

### Linux

Download `.AppImage` or `.deb` from [Releases](https://github.com/funAgent/ai-bubu/releases).

## Build from Source

### Prerequisites

- [Node.js](https://nodejs.org/) 22+
- [pnpm](https://pnpm.io/) 9+
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- Tauri 2 system dependencies: see [Tauri docs](https://v2.tauri.app/start/prerequisites/)

### Steps

```bash
# Clone the repo
git clone https://github.com/funAgent/ai-bubu.git
cd ai-bubu

# Install dependencies
pnpm install

# Development mode
pnpm tauri dev

# Development mode (with mock peer data)
pnpm dev:mock

# Build for production
pnpm tauri build
```

## Project Structure

```
packages/
├── app/                 # Tauri desktop application
│   ├── src/             # Vue 3 frontend
│   ├── src-tauri/       # Rust backend
│   ├── providers/       # AI tool monitor configs (TOML)
│   └── public/skins/   # Built-in skin assets
└── site/                # Astro marketing site
scripts/                 # Utility scripts
```

## Adding Custom Providers

AIbubu's monitoring is driven by TOML config files. Adding support for a new AI tool is as simple as writing a `.toml` file — no code changes needed. See the [Provider Configuration Guide](./packages/app/providers/README.md) for templates and instructions.

## Tech Stack

| Layer             | Technology                                          |
| ----------------- | --------------------------------------------------- |
| Desktop framework | Tauri 2, Rust                                       |
| Frontend          | Vue 3, Pinia, Vite                                  |
| Website           | Astro                                               |
| Testing           | Vitest                                              |
| Tooling           | pnpm workspace, ESLint, Prettier, Husky, commitlint |

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](./CONTRIBUTING.md) for details.

### Contributors

<a href="https://github.com/funAgent/ai-bubu/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=funAgent/ai-bubu" />
</a>

## Contact

<div align="center">

[![X (Twitter)](https://img.shields.io/badge/@funAgentApp-000000?style=flat&logo=x&logoColor=white)](https://x.com/funAgentApp)
[![X (Twitter)](https://img.shields.io/badge/@hash--panda-000000?style=flat&logo=x&logoColor=white)](https://x.com/hash-panda)

</div>

## Support

If AIbubu makes your coding sessions more fun, consider giving it a ⭐ — it helps others discover the project!

[![Star this repo](https://img.shields.io/github/stars/funAgent/ai-bubu?style=social)](https://github.com/funAgent/ai-bubu)

## Star History

<div align="center">

[![Star History Chart](https://api.star-history.com/svg?repos=funAgent/ai-bubu&type=date&legend=top-left)](https://star-history.com/#funAgent/ai-bubu&type=date&legend=top-left)

</div>

## Credits

- Pixel dinosaur characters by [arks](https://arks.itch.io/) (itch.io)

## License

[MIT](./LICENSE)
