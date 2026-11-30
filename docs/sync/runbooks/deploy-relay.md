# Deploying a relay of your own

Written for the builds of `day-planner` from commit `2902aa2` on (TT-SAL/taskdeck#76, "release: the signing scripts").

This puts the TaskDeck relay on **your own** free Cloudflare account, as a Worker with a random
name. Now it is the **test relay** of the rehearsal; the real relay later is the cutover's, which
says what differs. Everything here runs on **the Mac, in Terminal**, from a copy of the repository
(`rehearsal.md`, step 7 makes it). You do this part with a browser open beside it.

Things that are secret here: the Worker's name, the relay's address, the **create secret**, and your
Cloudflare account. Keep them **on paper** and out of the report.

## A. The account (once)

1. In a browser, make a free Cloudflare account at `dash.cloudflare.com` with an email address that
   you use for **nothing else** (a new address of its own).
2. In the account's security settings, add a **passkey** for signing in.
3. In the dashboard, open **Workers & Pages**. If it asks you to choose a **workers.dev subdomain**,
   choose a random one (letters and digits that mean nothing). Write the subdomain on paper: it is
   the part between the Worker's name and `.workers.dev` in the relay's address. If you cannot find
   or set it, **Stop**.

## B. The tools (once, on the Mac)

4. Check Node:

```sh
node --version
```

You should see `v22.` and more digits. If you see an older number or "command not found", install
**Node 22 (LTS)** from `nodejs.org`, open a new Terminal window, and run it again. **Stop** if it
still is not 22.

5. Go to the repository's folder (the one `rehearsal.md` step 7 made):

```sh
cd ~/taskdeck-rehearsal
```

6. Install the pinned wrangler, the tool that talks to Cloudflare. It is installed only inside
   `scripts/wrangler/`:

```sh
cd scripts/wrangler
npm ci --ignore-scripts
```

You should see `added` and a number of packages, and `found 0 vulnerabilities`. Keep
`--ignore-scripts`: it stops any package from running a program while it installs (three packages
of the tree have install scripts, `esbuild`, `workerd` and `fsevents`; wrangler bundles and checks
the Worker without them, as CI's own install does). Every package in `scripts/wrangler/package-lock.json`
was published at least seven days before the commit (CI checks it), but wrangler still runs on this
Mac while it uploads the two secrets (`SYNC.md` section 7 says what that means). If `npm ci` fails
or wrangler later says a binary is missing, **stop** and write it in the report; do not run
`npm install` and do not run the packages' scripts.

7. Tell the script where it is, and go back to the repository's folder:

```sh
export WRANGLER="$PWD/node_modules/.bin/wrangler"
cd ../..
```

(`WRANGLER` is set only in this Terminal window. If you open a new window later, do this step and
step 5 again.)

8. Check it:

```sh
"$WRANGLER" --version
```

You should see `4.166.0`.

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

You should see that you are logged in. **Stop** if not.

## D. A random name, and the relay's address

11. Make a random Worker name and keep it in this window:

```sh
NAME="td-$(openssl rand -hex 6)"
echo "$NAME"
```

You should see one line like `td-` and twelve letters and digits. **Write it on paper.**

12. The relay's address is `https://` + the name + `.` + your subdomain (step 3) + `.workers.dev`.
    Write the whole address on paper. Put your subdomain (lowercase, as the dashboard shows it) into this box in place of
    `SUBDOMAIN`, and run it to keep the address in this window:

```sh
ORIGIN="https://$NAME.SUBDOMAIN.workers.dev"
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

and under it a line of 64 letters and digits, then `Deployed. The relay origin is` and your
address. **Stop** if it ends with an error, and write the error's last lines.

If instead you see `could not read the list of secrets`, **no secret was changed** (the Worker's code
was uploaded again, which is harmless): no key was written (`deploy.sh` never takes a list it could not read for "no TOKEN_KEY", because a new `TOKEN_KEY` would
cut off every device). Read the lines wrangler said under it (usually the network or the login),
fix that and run the same command again. The same holds for `--open` and `--close`.

14. **Write the create secret on paper now.** It is shown once and not kept anywhere. Keep the
    window open. (Lost? `bash relay/deploy.sh --name "$NAME" --open` makes a new one.)

15. Check the relay answers (it should not say a Cloudflare error page):

```sh
curl -s -o /dev/null -w "%{http_code}\n" "$ORIGIN/"
```

You should see a three-digit number that is not `000`. (Any answer from the Worker, even a refusal,
means it is there.) **Stop** if you see `000`.

## F. The create secret, and closing it

The create secret lets a device make a board on this relay. It is typed once into the desktop
(`rehearsal.md`, "The made-up board"). **As soon as the board exists, close it:**

16. Close the create secret:

```sh
bash relay/deploy.sh --name "$NAME" --close
```

You should see `The create secret is deleted: no board can be created or seeded on` and your name.
Then **shred the paper's create secret**. If you need to make a board again, `--open` makes a new
secret (step 14).

## G. Deleting the test relay (at the end of the rehearsal)

17. In the Terminal window where `NAME` is still set (if not, type the name from paper instead of
    `"$NAME"`; and do steps 5 and 7 first), delete the Worker:

```sh
"$WRANGLER" delete --name "$NAME"
```

Answer `y` when it asks. You should see that the Worker was deleted.

18. In the browser, open **Workers & Pages** in the dashboard. The test relay's name must **not**
    be in the list. **Stop** if it still is.

19. Log wrangler out of your account:

```sh
"$WRANGLER" logout
```

You should see that you are logged out.

20. Shred the paper that holds the name and the address. Keep the Cloudflare account if you will
    deploy the real relay later; otherwise delete the account in the dashboard.

## What differs for the real relay (the cutover's runbook says it in full)

A new random name; the address written down in a safe place; the create secret opened only for the
one moment the board is made; the same steps B to F. Never reuse a test relay's name.
