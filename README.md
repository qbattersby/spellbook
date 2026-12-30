<div align="center">
  <img src="docs/images/icon.png" alt="" width="116">
  <h1>Spellbook</h1>
  <p><strong>A native macOS prompt library for people who have already tried “please.”</strong></p>
  <p>
    <a href="https://github.com/qbattersby/spellbook/releases/download/v1.7.0/Spellbook-1.7.0-macOS-arm64.zip"><strong>Download for Apple silicon</strong></a> ·
    <a href="https://github.com/qbattersby/spellbook/releases/download/v1.5.0/Spellbook-1.5.0-Tour.mp4">Watch the original 29-second tour with sound</a> ·
    <a href="https://github.com/qbattersby/spellbook/releases/download/v1.7.0/Spellbook-1.7.0-Browser.zip">Get the browser edition</a>
  </p>
</div>

[![Spellbook’s Everyday favourites with Bug Taxidermy and a filled-in checkout example](docs/images/everyday.png)](https://github.com/qbattersby/spellbook/releases/latest)

At 3:07 a.m. a skull climbed out of my USB hub and told me the checkout button worked twice.

“The tests are green,” I said.

He clicked it twice.

On Thursday, the second kayak arrived.

## In the event of a second kayak

Open **Spellbook**, press **⌘K**, and type **Bug Taxidermy**. You’ll get a prompt for turning a real bug into a small, permanent regression test. In the Mac app, star it, choose **Add fields**, and put **Kayak Emporium** in the project field. Tell the agent what happened in the task field.

> One customer. One cart. Two clicks, 80 ms apart. The payment provider received two requests. Write a failing test first. I am running out of garage.

Click **Copy prompt** to put the finished prompt on your clipboard. You decide where it goes. The skull has no shell access, no API key and, on the advice of counsel, no purchasing authority.

## The field guide

**8 skills** give you a way to work. **46 Forbidden Terms** give you something very specific to ask for. Each term pairs with a skill, a fictional problem and a way to check your answer.

| What just happened | Draw this | What you’ll ask for |
| --- | --- | --- |
| `render(true, false, 37)` survived another review | **Smell Like Pennies** | Give the flags names, explain the number and remove duplication. |
| The serializer put two socks in and returned one | **The Sock Eater** | Shrink a failing round trip to the smallest input that loses data. |
| Someone put “40% faster” in a PR and went camping | **Receipts or It Didn’t Happen** | Compare the workloads and bring back the raw timings. |
| The heading wraps like a ransom note | **Grotesk Misconduct** | Fix the worst line break, baseline and spacing issue. |
| Your agent has redesigned the login form six times | **Polish the Turd** | Decide what should win the eye, then fix the hierarchy. |
| You opened a thread last Tuesday and it’s still typing | **Catch Up** | Get the changes, the blocker and the next move in plain English. |

Try **⌘P** for Practice. You get first crack at a fictional problem. Reveal the answer check when you’re ready, or copy the exercise into a chat for feedback. Leave production out of this. It’s had a big week.

<p align="center">
  <a href="docs/images/swarm.png"><img width="49%" src="docs/images/swarm.png" alt="Swarm and its crowned bee crest"></a>
  <a href="docs/images/mischief.png"><img width="49%" src="docs/images/mischief.png" alt="A custom term called The CSS Poltergeist and its generated owl portrait"></a>
</p>

## The unholy jambalaya

Yes, this is one of those recipe blogs where you have to read about a stranger’s kayaks first.

Start with [Kit Langton’s gloriously cursed collection](https://skills.kitlangton.com/). Kit gave us the eight skills, the original 36 Forbidden Terms and the revelation that copying a prompt should feel like you’ve disturbed a tomb.

Bring it to a boil with [Rune](https://github.com/anomalyco/rune), the native Rust UI framework from [Anomaly](https://github.com/anomalyco). They built a GPU renderer, a text engine and a spring physics system. I used all three to give a rat the entrance of a heavyweight fucking champion.

Then I saw [@poteto’s post](https://x.com/poteto/status/2131783153215766591) about [xQc](https://x.com/xQc) rage-prompting and threw the measuring spoon out the window. Ten more terms went in. That’s how **Megacook** and **Rat Olympics** ended up in the same pot as **API Design**.

You’ll know it’s done when the rice looks you dead in the eye and says [**Boof the Cache**](native/voices/boof-the-cache.mp3).

## Write your own horrible little spell

Press **⌘N**, name the term, paste a prompt, pair it with a skill and save with **⌘Return**. Try this one.

> **The CSS Poltergeist**
>
> Find the invisible element eating my clicks. Show me its hit box, then evict it.

Each term gets a creature drawn locally from its saved ID. Rename the term and the creature still recognizes you. Use **⇧⌘N** to add a skill, with an optional link to an installed skill by name. **⌘E** edits a personal card.

### Find the spell you used yesterday

On the Mac, click a star or press **⌘B** to keep a favourite in **Everyday**. Next time you open Spellbook, you’ll start there. Your old bookmarks carry over.

Forgot what you called it? **By task** groups your own skills by topic. **Recent** lists the last 12 distinct cards you copied successfully. The history file stores only card IDs. The skull has agreed to forget the details of your checkout incident.

Personal prompts have optional **Project** and **Task** fields. On a built-in card, choose **Add fields**. Use `{{project}}` and `{{task}}` in a template to place the values exactly where you want them. Otherwise filled values follow the prompt. The preview shows what **Copy prompt** puts on the clipboard. Changing cards or opening a quick picker result clears the fields. Practice and Full skill keep their original text.

The personal editor also lets you change **Topic** and **When to use**. An optional local `discovery.json` in the Spellbook support folder maps card IDs to a `group`, a short searchable `action` beneath the title, search `keywords`, an `icon` from [the local artwork](native/src/sigils.rs) and an optional `task_example` phrase that a filled task replaces. These annotations stay separate from `terms.json`.

## Read the actual skill

The eight skill cards cover **Simplify**, **First Principles**, **API Design**, **Decisions**, **Catch Up**, **PR Brief**, **Effect** and **Swarm**. Pick Codex, Pi or OpenCode to copy the matching invocation. The corresponding skill needs to be installed in your agent to use that invocation.

**Full skill** reads your local `SKILL.md` from `~/.agents/skills/<name>/` or `~/.codex/skills/<name>/`, in that order. It renders headings, lists, emphasis, code and tables. **Copy full skill** preserves the original Markdown, including its YAML header.

The [skill index](https://skills.kitlangton.com/llms.txt) lists the source files. Review the instructions before installing any skill. Spellbook leaves your agent configuration alone. Plain prompts, practice cards and personal skills you write directly in the app work on a fresh install.

<details>
<summary><strong>Open the reader preview</strong> · The typography department has been released from the basement.</summary>

![Simplify in the Full skill reader, with a tactics heading, indented bullets and inline code](docs/images/reader.png)

</details>

## Installation and emergency exorcism

1. Download the [Apple silicon ZIP](https://github.com/qbattersby/spellbook/releases/download/v1.7.0/Spellbook-1.7.0-macOS-arm64.zip), unzip it and drag **Spellbook.app** to **Applications**. You’ll need macOS 12 or later.
2. This build is ad hoc signed and has no Apple notarization. macOS may block the first launch. Check the [release checksums](https://github.com/qbattersby/spellbook/releases/download/v1.7.0/SHA256SUMS.txt) and read [Apple’s guidance on opening apps](https://support.apple.com/en-us/102445) before deciding whether to open it.
3. Sound starts on. Music starts off. The first time a disembodied voice announces **Boof the Cache** in a meeting, press **⇧⌘M**.

### Is this skull current?

Click the **Spellbook** wordmark or choose **About Spellbook** in the app menu. The version and build sit right under the name. **What’s New** opens the release notes for that version. **Check for Updates…** checks GitHub for a newer release. You can also run it straight from the app menu.

For a manual update, the [latest release](https://github.com/qbattersby/spellbook/releases/latest) has the current Mac and browser downloads, release notes and matching checksums.

If you’re on 1.6 or earlier, install the Mac app once by hand. From 1.7 onward, turn on **Daily checks** in About to get a heads-up when a new build lands. You choose when to install and relaunch. Save or close any open card first. Sparkle verifies the signed feed and download. Your cards and recordings stay on your Mac.

**Motion note** — The native app plays fast zooms, bursts and lightning even when macOS Reduce Motion is on. The [lighter browser edition](https://github.com/qbattersby/spellbook/releases/download/v1.7.0/Spellbook-1.7.0-Browser.zip) runs offline on other platforms too. Unzip it and open `index.html` for the catalog, practice cards and browser-local bookmarks. Everyday, By task, Recent, prompt fields, the editor, the skill reader, animated creatures and audio live in the Mac app.

| Keys | What happens |
| --- | --- |
| **⌘K** · **⌘F** | Search the whole book · filter this shelf |
| **⌘1** · **⌘2** · **⌘3** | Skills · Terms · Everyday |
| **⌘4** · **⌘5** | By task · Recent |
| **↑** · **↓** | Browse cards, including while reading a full skill |
| **⌘D** · **⌘B** | Draw a card · toggle its star |
| **⇧⌘C** · **⌘P** | Copy · toggle Practice |
| **⇧⌘M** · **⇧⌘B** | Mute everything · toggle music |

Silence the announcer separately in **Audio**. The 54 built-in recordings play offline. Personal titles use macOS speech unless you supply `Voices/<card-id>.mp3`. Your cards, bookmarks, recent card IDs, recordings and audio settings live in `~/Library/Application Support/Spellbook/`. The app never sends a prompt to an agent or runs the commands inside it.

## Build from source

On a Mac with Apple’s Command Line Tools, current stable Rust, Cargo and Python 3, run the following from the repository root. The first build downloads the dependencies pinned in [Cargo.lock](native/Cargo.lock), including [Rune](https://github.com/anomalyco/rune).

```sh
cd native
cargo test --locked --release
out="$(mktemp -d)"
./build.sh "$out"
open "$out/Spellbook.app"
```

The build script downloads and checks the pinned Sparkle archive, then creates a locally signed app in a fresh directory. A plain Cargo build links to the latest release for manual downloads. It leaves your installed copy alone. With all eight matching skills installed, use `cargo test --locked --release -- --include-ignored` to exercise the full reader as well.

Run `"$out/Spellbook.app/Contents/MacOS/Spellbook" --check-voices` to decode the bundled and personal recordings without playing them. This exits nonzero for missing or unreadable clips, including personal cards that would use speech fallback.

[The catalog](catalog.js) feeds both editions. The [creatures](native/src/familiars.rs), [crests](native/src/crests.rs) and [soundtrack](native/src/audio.rs) are made in code. See [sources and credits](notices/SOURCES.md) for the original collection, voices, fonts and dependency notices.

### Shipping the next Mac update

On the release Mac, use Python 3.11 or later and the existing Sparkle signing key in Keychain. Run these steps from the repository root. Use a higher version and build number each time.

1. Run `python3 native/release.py bump 1.7.1 11` with the next version and build. Review the diff, test and commit on `main`.
2. Run `python3 native/release.py prepare --notes /absolute/path/notes.md --out /absolute/path/new-release` using a fresh directory outside the checkout. Inspect the notes, both ZIPs, signed appcast and checksums.
3. Run `python3 native/release.py publish --out /absolute/path/new-release` to push the commit and annotated tag together, publish the GitHub release and verify all four downloads and the latest update feed.

Keep the signing key private. Existing installations trust its public key in `Info.plist`.

---

Bound by [Quinn Battersby](https://battersby.ca/). If you find a bug, [open an issue](https://github.com/qbattersby/spellbook/issues) with what you clicked, what you expected and how many arrived.
