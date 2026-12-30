<div align="center">

# ototune

**A minimal, fast terminal music player for MPD built for daily listening and Japanese audio immersion.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/ototune/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/ototune/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/ototune?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.gif" alt="ototune showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/shuffle.svg?color=%2389b4fa" width="16" height="16" /> | **One-Key Immersion** | Press `i` to shuffle and loop the current folder, or `I` for your whole library. |
| <img src="https://api.iconify.design/lucide/bookmark.svg?color=%23a6e3a1" width="16" height="16" /> | **Resumes Exact Position** | Picks up from the same track and timestamp next time you open it. |
| <img src="https://api.iconify.design/lucide/search.svg?color=%23f9e2af" width="16" height="16" /> | **Instant Queue Search** | Press `/` to filter tracks live as you type. |
| <img src="https://api.iconify.design/lucide/eye-off.svg?color=%23cba6f7" width="16" height="16" /> | **Clean Library View** | Hides dotfiles and sync metadata automatically (toggle with `.`). |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

Requires a running MPD server (`127.0.0.1:6600` by default).

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/ototune/main/install.sh | bash
```

Update anytime:

```bash
ototune update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/ototune.git
cd ototune && cargo build --release
install -Dm 755 target/release/ototune ~/.local/bin/ototune
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
ototune                   # Open the player
ototune -i                # Start in shuffle + loop immersion mode
ototune -r                # Resume from your last saved position
ototune -a 127.0.0.1:6600 # Connect to a custom MPD address
```

Keys: `Space` play/pause, `Tab` switch panes, `i`/`I` immersion, `r` random, `e` repeat, `l` single, `+`/`-` volume, `/` search, `?` help, `q` quit.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
