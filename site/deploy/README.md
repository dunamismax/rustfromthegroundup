# Deploying rustfromthegroundup.com

The site runs on `ubuntu-vm` alongside the host's other sites and follows the
host's web platform contract (`docs/web-platform.md` in `ubuntu-vm-backup`):
Caddy (`/etc/caddy/sites/*.caddy`, changed only through `caddy-apply`), Node
26.13.1 at `/opt/node-26` with pnpm 12.18.0 (builds go through the `node-26`
wrapper), the host-wide deploy lock (`/usr/local/sbin/with-deploy-lock`), and
fix-forward deploys with a candidate check. At 1.0 the site has no database or
server-side accounts (`BUILD.md` Q-5): learner progress lives in browser
`localStorage` with `RFTGU1:` export/import transfer codes.

| What       | Where                                                                                                    |
| ---------- | -------------------------------------------------------------------------------------------------------- |
| Releases   | `/srv/www/rustfromthegroundup.com/releases/<commit>`, live one at `current`                              |
| App server | `rustfromthegroundup.service`, `/opt/node-26/bin/node build/index.js` on `127.0.0.1:4331`, `DynamicUser` |
| Caddy site | `/etc/caddy/sites/rustfromthegroundup.com.caddy` (automatic HTTPS)                                       |
| Build work | `/home/sawyer/web-work/rustfromthegroundup.com-<commit>/` (as `sawyer`)                                  |
| Logs       | `journalctl -u rustfromthegroundup`, `/var/log/caddy/rustfromthegroundup-*.log`                          |

DNS for `rustfromthegroundup.com` and `www` points straight at the host
(Cloudflare "DNS only"), so Caddy gets and renews the TLS certificates itself
(`BUILD.md` Q-2).

## First time only

As `sawyer`, check out the repository:

```sh
git clone https://github.com/dunamismax/rustfromthegroundup.git ~/github/rustfromthegroundup
```

No database or `/etc/web-apps/` credentials are required at 1.0.

## Every deploy

1. Push the commit to `main`.
2. As `sawyer`, build and test it in a fresh work directory. Nothing live
   changes:

   ```sh
   cd ~/github/rustfromthegroundup && git pull --ff-only && site/deploy/prepare.sh
   ```

   It refuses a dirty tree or a commit that is not `origin/main`, exports the
   commit with `git archive`, runs `pnpm install --frozen-lockfile`, `check`,
   `lint`, `test`, the Playwright end-to-end / WCAG 2.2 AA / CSP suite against
   the built server, the production build and a smoke test of `build/`, drops
   the `devDependencies`, and assembles the release (`REVISION`,
   `.node-version`, `package.json`, `build/`, `node_modules/`, `deploy/`).

3. As root, run the cutover command that `prepare.sh` prints:

   ```sh
   /usr/local/sbin/with-deploy-lock /home/sawyer/web-work/rustfromthegroundup.com-<commit>/src/site/deploy/cutover.sh /home/sawyer/web-work/rustfromthegroundup.com-<commit>
   ```

Cutover runs every step in one locked process and stops at the first failure,
naming the step:

2. **Stage** the release as `releases/<commit>` (root-owned, read-only for
   everyone else, checked against the prepared checksums).
3. **Candidate:** start a transient copy of the release's own unit file
   (`rustfromthegroundup-candidate.service`, same account, sandbox and Node)
   from the release directory on a free port in 4400-4499, then check `/healthz`
   (`{"status":"ok","revision":"<commit>"}`) and the smoke check (main pages,
   sitemap, search index, OG images, lesson zip, a 404). It is always stopped
   and removed afterwards, also when the cutover fails or is interrupted.
4. **Switch:** install the unit file if it changed (a copy is checked with
   `systemd-analyze verify` first, so a unit that fails never replaces the
   installed one), point `current` at the release and restart the service.
5. **Verify** `/healthz` and the smoke check on port 4331, and that the running
   process is `/opt/node-v26.13.1-linux-x64/bin/node` in the new release
   directory with its `REVISION` (as `bin/web-live` reports it).
6. **Caddy:** only if the release's fragment differs from the installed one,
   `caddy-apply rustfromthegroundup.com <fragment>`.
7. **Public check** over HTTPS through the local Caddy (`/healthz`, the pages,
   `/version.txt`, security headers, the lesson source files' `Content-Type`,
   the course zip download, the `www` redirect), that no other site's files
   changed, and a `web-deploy` line in the journal.

## If a deploy fails

Deploys fix forward only. Cutover stops at the first failed step and says which.
Up to and including the candidate check the previous release is still serving
and nothing needs cleaning up. If the switch or the live check fails, read
`journalctl -u rustfromthegroundup`, fix the cause in a new commit, and deploy
that; if the candidate check missed it, extend the check in the same commit.

## Checks

```sh
curl -s https://rustfromthegroundup.com/healthz       # {"status":"ok","revision":"<commit>"}
curl -s https://rustfromthegroundup.com/version.txt   # the live commit
curl -sI https://rustfromthegroundup.com/lessons/01-hello-world/files/src/main.rs | grep -i content-type   # text/plain; charset=utf-8
curl -sI https://www.rustfromthegroundup.com/ | grep -iE 'HTTP/|location:'   # 301 -> https://rustfromthegroundup.com/
sudo /home/sawyer/github/ubuntu-vm-backup/bin/web-live rustfromthegroundup.service   # node, release, revision, state
systemctl status rustfromthegroundup
```
