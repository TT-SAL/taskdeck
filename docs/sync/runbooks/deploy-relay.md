# Deploying a relay of your own

Written for the release you sign in the cutover, and for the builds of `day-planner` named at the top of `README.md` (the pull request and commit from which these pages are true): the scripts and screens these pages name changed in the pull requests it lists, so an earlier commit differs.

This puts the TaskDeck relay on **your own** free Cloudflare account, as a Worker with a random
name. In the rehearsal it is the **test relay**; for your real board it is the cutover's relay
(`cutover.md` step 15), and "What differs for the real relay", at the end, says what changes.
Everything here runs on **the Mac, in Terminal**, from a copy of the repository: the rehearsal's
(`rehearsal.md`, step 7 makes it) for a test relay, `~/taskdeck` at a verified release tag for a
real one. You do this part with a browser open beside it.

Things that are secret here: the Worker's name, the relay's address, the **create secret**, and your
Cloudflare account. Keep them **on paper** and out of the report.

## A. The account (once)

1. In a browser, make a free Cloudflare account at `dash.cloudflare.com` with an email address that
   you use for **nothing else** (a new address of its own).
2. In the account's security settings, add a **passkey** for signing in, and a **second** way in
   that does not live on the Mac: a second passkey on another device, or Cloudflare's backup codes
   on paper with the sheets. Give the new email address its own long password and a second factor.
   Without one, a lost Mac means you can no longer delete a Worker or close a create secret.
3. In the dashboard, open **Workers & Pages**. If it asks you to choose a **workers.dev subdomain**,
   choose a random one (letters and digits that mean nothing). Write the subdomain on paper: it is
   the part between the Worker's name and `.workers.dev` in the relay's address. If you cannot find
   or set it, **Stop**.

## B. The tools (once, on the Mac)

4. Check Node:

```sh
node --version
```

You should see `v22.12` or a later `v22.` (for example `v22.23.5`). If you see an older number
(wrangler refuses to run below 22.12.0), another major version or "command not found", install
**Node 22 (LTS)** from `nodejs.org`, open a new Terminal window, and run it again. **Stop** if it
still is not 22.12 or later.

5. Go to the repository's folder: `~/taskdeck-rehearsal` (the one `rehearsal.md` step 7 made) for
   the test relay; `~/taskdeck` for a real relay, at the verified release tag (the end of this
   page). Never the other one.

```sh
cd ~/taskdeck-rehearsal
```

6. Install the pinned wrangler, the tool that talks to Cloudflare. It is installed only inside
   `scripts/wrangler/`:

```sh
cd scripts/wrangler
npm ci --ignore-scripts --no-audit --no-fund
```

You should see `added` and a number of packages. Keep
`--ignore-scripts`: it stops any package from running a program while it installs (three packages
of the tree have install scripts, `esbuild`, `workerd` and `fsevents`; wrangler bundles and checks
the Worker without them, as CI's own install does). Every package in `scripts/wrangler/package-lock.json`
was published at least seven days before the commit (CI checks it), but wrangler still runs on this
Mac while it uploads the two secrets (`SYNC.md` section 7 says what that means). If `npm ci` fails
or wrangler later says a binary is missing, **stop** and write it in the report; do not run
`npm install` and do not run the packages' scripts. If npm prints any other line, about
vulnerabilities or suggesting `npm audit fix`, write it in the report and go on: **never** run
`npm audit fix`, `npm update` or `npm install` here, because they change the pinned packages and
run their scripts.

7. Go back to the repository's folder (this works from `scripts/wrangler` and from the
   repository's folder alike), and tell the script where wrangler is:

```sh
cd "$(git rev-parse --show-toplevel)"
export WRANGLER="$PWD/scripts/wrangler/node_modules/.bin/wrangler"
```

(`WRANGLER` is set only in this Terminal window. In a new window, do step 5 and then this step;
not step 6, `node_modules` is installed already. Step 8 must then print `4.166.0`.)

8. Check it:

```sh
"$WRANGLER" --version
```

You should see `4.166.0`. **Stop** if you see anything else: `Wrangler requires at least Node.js
v22.12.0` means go back to step 4; "No such file" means do step 7 again, from the repository's
folder.

9. Try the build without uploading anything (`--dry-run` uploads nothing and needs no login):

```sh
bash relay/deploy.sh --dry-run
```

You should see `Total Upload:`, the line `--dry-run: exiting now.`, and then a list of three files:
`README.md`, `worker.js` and `worker.js.map`. **Stop** if it ends with an error.

## C. Log in to Cloudflare (once)

10. Log in. A browser window opens; sign in with your passkey and allow wrangler:

```sh
"$WRANGLER" login
```

You should see that you are logged in. **Stop** if not. (If `echo "$WRANGLER"` prints nothing, do
steps 5 and 7 first.)

## D. A random name, and the relay's address

11. Make a random Worker name and keep it in this window:

```sh
NAME="td-$(openssl rand -hex 6)"
echo "$NAME"
```

You should see one line like `td-` and twelve letters and digits. **Write it on paper.**

12. The relay's address is `https://` + the name + `.` + your subdomain (step 3; if you no longer
    have the paper, the dashboard shows it under **Workers & Pages**, and it stays the same for the
    account) + `.workers.dev`.
    Write the whole address on paper. Run the first line, type your subdomain (lowercase, as the
    dashboard shows it) and press Enter (this keeps it out of the shell's history); then the other
    two, to keep the address in this window:

```sh
read -r SUB
ORIGIN="https://$NAME.$SUB.workers.dev"
echo "$ORIGIN"
```

You should see your address.

## E. Deploy

13. Deploy:

```sh
bash relay/deploy.sh --name "$NAME" --origin "$ORIGIN"
```

You should see wrangler upload the Worker, then `TOKEN_KEY is set on` and your name (it is never
shown), then:

```
The create secret, shown once. Give it to the device that creates or seeds the board,
```

then a line `then run: bash relay/deploy.sh --name` and your name `--close` (**do not run it now**:
step 16 says when), and under it, indented by two spaces, a line of 64 characters (the digits 0 to
9 and the letters a to f): the create secret. Then `Deployed. The relay origin is` and your
address; that line only repeats the address you typed, so it proves nothing. Look instead at the
address wrangler itself printed after the upload (the line with `https://` and `.workers.dev` under
`Deployed` and your name `triggers`; not the `RELAY_ORIGIN` line of the bindings, which only echoes
what you typed and always matches): it must be exactly your address (check the words). **Stop** if
it differs: the subdomain was wrong,
and the address is baked into the Worker; delete this Worker (step 17, with its name) and do steps
11 to 13 again. **Stop** too if it ends with an error, and write the error's last lines.

If the error came after `TOKEN_KEY is set on` (the create secret's upload failed), do not deploy
again: a second run says `TOKEN_KEY is already set on` and your name `and stays as it is`, which is
right (that key is never replaced), and it shows no create secret. Run
`bash relay/deploy.sh --name "$NAME" --open` instead (step 14).

If instead you see `could not read the list of secrets`, **no secret was changed** (the Worker's code
was uploaded again, which is harmless): no key was written (`deploy.sh` never takes a list it could not read for "no TOKEN_KEY", because a new `TOKEN_KEY` would
cut off every device). Read the lines wrangler said under it (usually the network or the login),
fix that and run the same command again. The same holds for `--open` and `--close`.

14. **Write the create secret on paper now.** It is shown once and not kept anywhere. Keep the
    window open (the cutover: until its step 24). (Lost? `bash relay/deploy.sh --name "$NAME" --open`
    makes a new one.)

15. Check the relay answers, and that it is yours:

```sh
curl -s "$ORIGIN/"; echo
```

You should see exactly `{"error":"relay/not_found"}` (the Worker refusing a request for nothing).
**Stop** at `relay/misconfigured`, at any page of HTML, at no output, or at "Could not resolve
host": check the subdomain (step 3 and step 12). A wrong address is baked into the Worker: delete
it (step 17) and do steps 11 to 13 again.

## F. The create secret, and closing it

The create secret lets a device make a board on this relay. It is typed once into the desktop
(`rehearsal.md`, "The made-up board and Create", step 13). **As soon as the board exists, close it:**

16. Close the create secret:

```sh
bash relay/deploy.sh --name "$NAME" --close
```

wrangler asks `Are you sure you want to permanently delete the secret CREATE_SECRET on the Worker`
and your name: answer `y`. You should see wrangler's `Success! Deleted secret CREATE_SECRET` (check
the words), then `The create secret is deleted: no board can be created or seeded on` and your
name. **Stop** if either line is missing, or if it says `CREATE_SECRET is still set`: it was not
deleted; run the same command again and answer `y` (running it again is safe: when the secret is
gone it says `nothing to delete`). Only then **shred the paper's create secret**. If you need to
make a board again, `--open` makes a new secret (step 14).

In a new Terminal window (or after step 15's window was closed), set the window up first: at the
`read` line type the name from paper and press Return (this keeps it out of the shell's history); you
must be logged in (step 10):

```sh
cd ~/taskdeck-rehearsal
export WRANGLER="$PWD/scripts/wrangler/node_modules/.bin/wrangler"
read -r NAME
bash relay/deploy.sh --name "$NAME" --close
```

(`~/taskdeck` in place of `~/taskdeck-rehearsal` for the cutover's real relay.)

## G. Deleting a Worker (the test relay at the end of the rehearsal; or an old board's, `lost-device.md` D)

17. Delete the Worker. Take its name **from the paper**, never from `$NAME`: a window in which
    you deployed another Worker since holds that one's name, and deleting a Worker deletes every
    board on it. You need `WRANGLER` set (steps 5 and 7, in a new window) and the login of step 10.
    Run the first line, type the name and press Enter, and look at what the second prints:

```sh
read -r OLD
echo "$OLD"
"$WRANGLER" delete --name "$OLD"
```

It must be the name on the paper of the Worker to delete (for a lost-device reset: the old board's,
never the one you just deployed). wrangler then asks for confirmation naming the Worker: answer
`y` only if that is the name to delete. You should see that the Worker was deleted.

18. In the browser, open **Workers & Pages** in the dashboard. The name of the deleted Worker must
    **not** be in the list, and the name of any Worker you keep must still be. **Stop** if not.

19. Log wrangler out of your account (for a real relay, do this as soon as step 16 is done, and
    log in again with step 10 only for the next `--open`, `--close` or step 17):

```sh
"$WRANGLER" logout
```

You should see that you are logged out (check the words).

20. Shred the paper that holds the name and the address of the **deleted** Worker. Keep the
    Cloudflare account if you will deploy the real relay later; otherwise delete the account in
    the dashboard.

## What differs for the real relay (the cutover's runbook says it in full)

A new random name; the address written down in a safe place; the create secret opened by the
first deploy and closed (step 16) as soon as the board exists, its paper the only copy until then;
the same steps B to F; then step 19's logout at once. Never reuse a test relay's name.

**Which copy of the repository.** Work in `~/taskdeck`, never in `~/taskdeck-rehearsal` (it may be
gone, or an older commit that nothing verified). Put the release tag your devices run in place of
`vX.Y.Z` and do `install-macos.md` R1 (its one `verify-tag` command): stop at any `STOP`. Then do
steps 4 to 9 in `~/taskdeck` (step 6 again, because the lockfile belongs to that tag), step 10
if you are logged out, and steps 11 to 16.

**Another real relay, or deleting a real Worker** (`lost-device.md`, section D): the same, with a
new random name for the new relay (never the old Worker's, never the test relay's), the address
and the create secret on the new sheet's paper, and step 16 as soon as the new board exists. To
delete the old board's Worker, do the tag check above, steps 5 and 7, step 10, then steps 17 to 19
with the old Worker's name from its paper.
