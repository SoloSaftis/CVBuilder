<div align="center">

# CVBuilder

**A free CV builder that recruiters and applicant-tracking systems read correctly.**

Windows · Mac · Linux · 86 languages · works offline · free and open source

| Your computer | Download | Or |
|:--|:--|:--|
| 🪟 **Windows** 10 or 11 | [**⬇️ Download for Windows**](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-windows-x64-portable.zip) | <a href="https://apps.microsoft.com/detail/9NCKXG5ZTL7L"><img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Get it from Microsoft" width="150"></a> |
| 🍎 **Mac** with Apple chip (M1 or newer) | [**⬇️ Download for Mac**](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-macos-arm64.zip) | |
| 🐧 **Linux** | [**⬇️ Download for Linux**](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-linux-x86_64.AppImage) | [tar.gz](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-linux-x86_64-portable.tar.gz) |

<a href="https://buymeacoffee.com/solosaftis"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy me a coffee" height="50"></a>

If CVBuilder helped you get the job, a small tip is a nice thank-you: buy me a coffee. CVBuilder stays free either way.

<img src="assets/screenshots/cvbuilder.png" alt="CVBuilder: the form on the left, the CV exactly as it will be downloaded in the middle, and the AI assistant on the right" width="900">

</div>

## What it does

- **Import your old CV** – Word, PDF, RTF, text, LinkedIn export, Europass or JSON Resume, read offline into jobs, education and skills. Or start from scratch. Export to JSON Resume.
- **See the real pages while you type** – the preview is exactly the PDF and Word file you download.
- **Match the job ad** – paste the ad and see which of its keywords your CV is missing, and its must-haves and nice-to-haves with where your CV shows each.
- **One full CV, tailored copies** – hide jobs, lines or skills for one application and save a copy; the full CV stays as it is.
- **Interview prep sheet** – the claims and gaps an interviewer is likely to ask about, with room for your notes.
- **Offline spell check** in the language of your CV.
- **Recruiter checklist** – advice from recruiters and ATS, and what is missing before you send it.
- **31 designs**, your own colours and page layout. One column of real text, so every design reads the same in an ATS. PDFs are tagged for screen readers (PDF/UA).
- **86 languages** for the menus and for the CV's headings and dates.
- **Saves like Word** – Ctrl+S, a reminder before closing, and autosave every 5 minutes.
- **Optional AI assistant** – Claude, ChatGPT, Gemini, Grok or a local model. You see every change and can undo it.

**Your CV stays on your computer.** No account, no ads, no tracking. Nothing is sent anywhere unless you connect an AI service yourself ([privacy policy](PRIVACY.md)).

<div align="center">
<img src="assets/screenshots/checklist.png" alt="The recruiter checklist next to the CV" width="900">
</div>

## Download

| Your computer | Download | Then |
|---|---|---|
| **Windows** 10 or 11 | [⬇️ Download for Windows](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-windows-x64-portable.zip) | Open the folder and double-click **CVBuilder**. Or [get it from the Microsoft Store](https://apps.microsoft.com/detail/9NCKXG5ZTL7L): installs and updates by itself, no warning |
| **Mac** with Apple chip (M1 or newer) | [⬇️ Download for Mac](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-macos-arm64.zip) | Open it and drag **CVBuilder** to Applications |
| **Linux** | [⬇️ Download for Linux](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-linux-x86_64.AppImage) | Right-click → Properties → allow running as a program, then double-click it ([folder version](https://github.com/SoloSaftis/CVBuilder/releases/latest/download/CVBuilder-linux-x86_64-portable.tar.gz)) |

<details>
<summary><b>Your computer warns you the first time?</b></summary>

The app is not signed yet, so you may see a warning once:

- **Windows** says "Windows protected your PC": click **More info**, then **Run anyway**.
- **Mac** says Apple "could not verify" CVBuilder: click **Done**, open System Settings → Privacy & Security, scroll down and click **Open Anyway** next to CVBuilder.

</details>

All versions and what changed: [Releases](https://github.com/SoloSaftis/CVBuilder/releases).

## User guide

How to use every part of CVBuilder, in plain language: [docs/user](docs/user/README.md).

## For developers

Rust (egui). Build for this computer with `cargo build --release -p cvbuilder-windows` (or
`-linux`, `-macos`) and run the tests with `cargo test --workspace --release`. The app's code is
in `crates/`, the platform launchers and packaging in `platforms/`. CVBuilder is also an MCP
server, so AI apps such as Claude Code can work on the open CV.

## Licence

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. A contribution you submit is
licensed the same way. Bundled components keep their own licences (`THIRD-PARTY.txt` in each
package). Designs from Reactive Resume (MIT, © Amruth Pillai) and RenderCV (MIT, © Sina Atalay
and contributors) are remakes on CVBuilder's own layout; their licence texts are in
`assets/licenses/`. Your own designs: [`crates/cv-core/DESIGN-FORMAT.md`](crates/cv-core/DESIGN-FORMAT.md).
WordCraft and the Craft AI integrations are by the ArtCraft/storytold contributors.
[Code signing policy](CODE_SIGNING_POLICY.md): free code signing provided by
[SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).
