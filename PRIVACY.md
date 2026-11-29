# Privacy policy

CVBuilder runs on your own computer. It has no account, no analytics, no advertising and no
automatic update check, and it does not send your CV or anything else to the CVBuilder project.

## What stays on your computer

- Your CV, drafts, photo and settings. In the portable version they are kept in the
  `CVBuilder-data` folder next to the program; otherwise in your user folder. You can turn off
  "Remember the draft on this computer" in the status bar.
- Your ready answers for application forms (work permit, notice period, salary expectation,
  references and the like), if you write any. They are kept in the same data folder, never in
  the CV file or the CV, and are not sent to an AI. "Delete all answers" removes them.
- Your interview notes (the notes you write on the interview sheet). They are kept in
  `intervju-notater.json` in the same data folder, separately for each CV and job, and are never
  sent anywhere, not even to an AI. "Delete all notes" on the interview sheet removes them.
- API keys you enter for an AI service are kept in your operating system's keychain (Windows
  Credential Manager, macOS Keychain, Secret Service on Linux), not in a file.
- The spell check runs on your computer; your text is never sent anywhere to be checked. The
  words you add ("Add to my words") are kept in `my-words.txt`, and the dictionaries you
  download or pick in the `dictionaries` folder, both in the same data folder. Delete them to
  forget them.

## When CVBuilder uses the internet

Only when you ask it to:

- **Fetching a job ad** from a link you enter: CVBuilder downloads that page.
- **Checking for updates** (Help → Check for updates): CVBuilder asks GitHub for the number of
  the newest version. Nothing about you or your CV is sent, and nothing is downloaded by itself.
- **Downloading a spelling dictionary** (in the spell check, for a language that has none built
  in): CVBuilder downloads that dictionary from GitHub (raw.githubusercontent.com) and checks it
  against a fixed checksum. Only the file is asked for; nothing about you or your CV is sent.
- **The AI assistant**, if you connect one: what you send in the chat, and the parts of your CV
  the assistant needs, go to the service you chose (Anthropic Claude, OpenAI ChatGPT, Google
  Gemini or xAI Grok), under that service's own privacy policy. A local model (Ollama,
  LM Studio …) at `localhost`, `127.x.x.x` or `[::1]` stays on your computer: CVBuilder talks to
  it directly, even when a proxy is set for the system. Any other address, a server on your
  network included, is told as leaving the computer. Without a connected AI, nothing is sent.
- **MCP:** while CVBuilder is open, AI apps on the same computer that you connect to it (such as
  Claude Code) can read and edit the open CV. The connection is only on this computer
  (127.0.0.1) and needs a key that only CVBuilder knows; nothing is reachable from other
  computers.

## Contact

Questions or concerns: open an issue at https://github.com/SoloSaftis/CVBuilder/issues.
