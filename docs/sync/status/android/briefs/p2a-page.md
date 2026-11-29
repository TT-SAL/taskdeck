# P2a: the forked page

Milestone M2, plan §6.6 item 3 and §6.10 item 2 (the page's side). Common rules: `README.md` beside
this file. Task id `p2a`. **You run at the same time as P2b**, who builds the shell around the page
(the WebView, the asset handler, `android/page/guard.js`, the bridge's Kotlin side) and the
instrumented tests. You own `android/page/index.html`, `android/page/test/` and the two vector
files below; nothing else. Stage only your own files by name.

## Goal

`android/page/index.html`: the fork base changed exactly as `bridge.md` §8.2 (S-01 to S-20) and §8.3
(A-01 to A-09) state, nothing else (BRIDGE-FORK-001, -002, -003; BRIDGE-GEN-009: `src/phone.html` is
never edited; `desktop` has removed it from the tree, so the fork base comes from git history). A
reviewer reads `diff -u <(git show 1cfff2f:src/phone.html) android/page/index.html` and finds every
hunk belongs to exactly one item.

## Read

`bridge.md` §2 ("fork base"), §5.2 to §5.6 (the envelope the page's bridge client speaks: `ready`,
`req`, `res`, `ev`), §5.8 (the panel texts), §6.2 and §6.3 (the routes and verbs the page calls),
§8 in full, §9.4 (the policy and its hash), §9.5 (`ttHtml`), §19 (the two vector files you write),
README §7 (`docs/sync/spec/README.md`, the vector format). The fork base's lines as §8 names them,
in parts (`git show 1cfff2f:src/phone.html | sed -n …`, or `sed -n` on your copy), never the whole
file at once.

## What to build

1. **The fork base, unchanged, first.** `git show 1cfff2f:src/phone.html > android/page/index.html`;
   check its SHA-256 is `61d13f54d6d6320e8315750935b25fafe0cabca24ad45d7ef88e577ac8f787d5`; commit it
   alone: `android: the fork base of the page, unchanged (stage in progress)`. P2b builds against it
   from then on.
2. **S-01 to S-20, then A-01 to A-09**, in the order the spec lists them, each exactly as written;
   one commit per group of related items is fine (subjects name the items). Where an item's
   text is cut short in your reading, read the whole paragraph. Where the spec and the fork base
   disagree (a line number off, an identifier spelled differently), follow the spec's intent, do
   the least change, and record it in notes.md (`p2a-<n>`). Comments inside a changed hunk may be
   rewritten so they stay true.
3. **The policy's hash** (S-01, §9.4): the `<meta>` policy carries `script-src 'sha256-<H>'` with `<H>`
   the base64 of SHA-256 over the inline script's content, from the byte after `<script>` to the
   byte before `</script>`. Recompute it after your last change to the script (a one-line `node` or
   `python3` command over the file); P2b's Gradle task fails the build when it does not match.
4. **The two pure functions** stand alone between their markers: `/* td:ttHtml:begin */` …
   `/* td:ttHtml:end */` (S-16, §9.5) and `/* td:syncText:begin */` … `/* td:syncText:end */` (A-03),
   each using no other name of the page.
5. **Their vectors** (§19, README §7): `crates/taskdeck-android/tests/vectors/tt-policy.json` (every
   rule of §9.5 steps 1 to 3 met and missed at least once, the page's three real callers' output
   accepted) and `crates/taskdeck-android/tests/vectors/sync-line.json` (every row of A-03's table and
   every suffix, `time()` today and another day, with `TZ=UTC` and `LANG=en_GB.UTF-8`).
6. **The Node tests** `android/page/test/page-functions.test.mjs` (`node --test`, Node 22, no npm
   packages): extract each function's source between its markers from `android/page/index.html`,
   evaluate it (`new Function` or `vm`), and check every case of its vector file; plus checks that
   prove the fork's "Result" lines that a text search can prove: no `fetch(`, `localStorage`,
   `sessionStorage`, `indexedDB`, `caches`, `document.cookie`, `serviceWorker`, `navigator.geolocation`,
   `/api/wait`, token identifiers, `<link`, `<script src`; exactly one inline `<script>` without a
   `type` (BRIDGE-FORK-003); `<!--td-prefs-->` exactly once inside `<head>`; the `<meta>` hash
   matches the script. Run with `TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/`.
   Tell P2b the command (your answer's `next`), who adds it to `android/ci.sh unit`.

## Done

`TZ=UTC LANG=en_GB.UTF-8 node --test android/page/test/` passes; the page parses (open it in Node
with a quick check that the inline script compiles: `new Function(script)` throws nothing); every
item S-01 to S-20 and A-01 to A-09 done or listed in `not_done` with why. Commit and push.

Answer with: `done`, the items done, every place you departed from the spec's text (with its
notes.md id), `not_done`, `next`.
