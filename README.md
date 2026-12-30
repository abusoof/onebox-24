<p align="center"><img src="assets/logo-256.png" width="128" alt="logo"></p>

<h1 align="center">Onebox 24 (beta)</h1>

<p align="center"><b>Run a Minecraft Bedrock server 24/7 on your own Windows PC: completely free, and your friends join it from Xbox through the friends list.</b></p>

<p align="center" dir="rtl">شغّل سيرفر ماينكرافت بيدروك 24/7 على حاسبتك، مجاناً بالكامل، وأصدقاءك يدخلون عليه من الإكس بوكس من قائمة الأصدقاء.</p>

> [!IMPORTANT]
> **Onebox 24 is in beta.** Expect bugs and changes between versions. The app backs up every world once a day, but keep your own copy of any world you care about. Found a problem? [Open an issue](../../issues).
>
> **Coming from 0.4.5 or older?** Those versions were called One Click 24 and cannot find this one by themselves. Right-click its icon beside the clock, choose **Stop all and exit**, then download **`oc24.exe`** from [Releases](../../releases/latest) and run it once; your worlds, backups and accounts stay.

<p dir="rtl"><b>Onebox 24 نسخة تجريبية (بيتا).</b> قد تجد أخطاء وتغييرات بين الإصدارات، فاحتفظ بنسخة عندك من أي عالم يهمك.</p>

<p dir="rtl"><b>عندك 0.4.5 أو أقدم؟</b> كان اسمها One Click 24 ولا تجد هذا الإصدار وحدها. اضغط بالزر الأيمن على أيقونته قرب الساعة واختر <b>Stop all and exit</b>، ثم نزّل <code>oc24.exe</code> من صفحة الإصدارات وشغّله مرة واحدة، وتبقى عوالمك ونسخك وحساباتك كما هي.</p>

<p align="center"><img src="docs/worlds.png" width="860" alt="The list of worlds: one is running, one is stopped"></p>

---

## What it does

- Downloads and runs the official **Minecraft Bedrock Dedicated Server** for you.
- Signs a second Xbox account in as a small bot, so your world shows up in your friends' **Friends** tab on Xbox, PlayStation, Switch, phone and PC. No IP addresses to type.
- Keeps the server alive 24/7: restarts it if it stops, keeps the PC awake, backs the world up every day.
- Many worlds, many Xbox accounts, one window. Players, roles, allow-list, game rules, chat, backups and the server console, all with buttons.
- Adds mods, texture packs and shaders from CurseForge or from a file, and lets you choose which one wins.
- Checks your network (normal router or CGNAT) and tells you exactly what to fix when friends cannot join.
- One program, written in Rust. The engine that runs the servers uses no third-party libraries, and the window is drawn with [Slint](https://slint.dev). Made to run on weak PCs.

## Inside the app

| Mods and packs | Players |
| --- | --- |
| ![The mods of a world, each with a check button, settings and an on or off switch](docs/mods.png) | ![The players of a world with their roles, and a switch that lets only players on the list join](docs/players.png) |
| **World settings** | **Backups** |
| ![The settings of a world: name, picture, server version, Xbox account, game mode and difficulty](docs/settings.png) | ![Daily backups of a world, each with a restore button](docs/backups.png) |

Player and account names in the pictures are changed.

## Download

1. Open [Releases](../../releases/latest) and download **`oc24.exe`**.
2. Run it. It offers to install itself in `C:\MinecraftServer\app` and adds a Start menu and desktop shortcut.
3. The first-time setup walks you through: choose a server version, create or import a world, sign in the bot's Xbox account, check the network.

Windows 10 or 11, 64-bit. Use a **second** Xbox account for the bot, not your own.

## How friends join

Your friend adds the bot account as a friend. The world then appears in their Friends tab; they click it and join.

If your internet is behind **CGNAT** (common on mobile and some home ISPs), friends outside your home cannot reach the server directly. The app detects this and helps you set up a free [playit.gg](https://playit.gg) UDP tunnel.

## Build from source

```
cargo build --release
```

Needs the Rust MSVC toolchain (`x86_64-pc-windows-msvc`). The programs are `target/release/oc24.exe` (the app) and `oc24cli.exe` (command line).

## License

GPL-3.0. The Xbox friends-list part was written with reference to [MCXboxBroadcast](https://github.com/MCXboxBroadcast/Broadcaster) (GPL-3.0). The window uses [Slint](https://slint.dev) under its GPL-3.0 license and the font Pixelify Sans under the [SIL Open Font License](assets/fonts/OFL.txt).

Not affiliated with Mojang or Microsoft. Minecraft is a trademark of Mojang Studios. The server program is downloaded from minecraft.net by the app and is never included here.
