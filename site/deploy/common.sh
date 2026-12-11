#!/usr/bin/env bash
# Shared shell glue for rustfromthegroundup.com deploys on ubuntu-vm. Sourced by
# prepare.sh and cutover.sh; see README.md. The flow is the host's web platform
# contract (ubuntu-vm-backup docs/web-platform.md): build and test outside the
# lock, then stage, check a candidate, switch and verify inside it. Fix forward
# only.
# shellcheck shell=bash disable=SC2034
set -Eeuo pipefail

NAME=rustfromthegroundup
HOST=rustfromthegroundup.com
SRV=/srv/www/rustfromthegroundup.com
# The SvelteKit server (adapter-node) on loopback. Other sites' ports are in
# the contract's port table; checked with `ss -ltn` and /etc/caddy/sites before
# reserving 4331. Release candidates use a free port in 4400-4499.
PORT=4331
CANDIDATE_PORTS=(4400 4499)
FRAGMENT=rustfromthegroundup.com
SITE=/etc/caddy/sites/$FRAGMENT.caddy
SERVICE=rustfromthegroundup.service
UNIT=/etc/systemd/system/$SERVICE
CANDIDATE=rustfromthegroundup-candidate.service
# Node 26 from the platform path, for runtime and for host-side checks. Builds
# use the /usr/local/bin/node-26 wrapper, which also puts pnpm on PATH.
NODE=/opt/node-26/bin/node
NODE_VERSION=26.13.1
# The prepared release inside a candidate directory.
RELEASE_DIR=release

die() { echo "ERROR: $*" >&2; exit 1; }
step() { printf '\n== %s\n' "$*"; }

# Privileged steps run only inside the host-wide lock, as descriptor 9.
require_lock() {
  [[ $EUID == 0 ]] || die 'run as root through /usr/local/sbin/with-deploy-lock'
  [[ $(readlink /proc/$$/fd/9) == /run/web-deploy/lock ]] || die 'shared deployment lock descriptor 9 is required'
  flock -n 9 || die 'shared deployment lock is not held'
}

# Things this deploy must never change: other sites and the shared Caddy setup.
preserved() {
  sha256sum /etc/caddy/Caddyfile /usr/local/lib/caddy/caddy
  find /etc/caddy/sites -maxdepth 1 -type f ! -name "$FRAGMENT.caddy" -print0 | sort -z | xargs -0 -r sha256sum
  find /etc/systemd/system -maxdepth 1 -type f -name '*.service' ! -name "$SERVICE" -print0 | sort -z | xargs -0 -r sha256sum
  find /srv/www -mindepth 2 -maxdepth 2 -name current ! -path "$SRV/current" -printf '%p -> %l\n' | sort
}

# Fetch URL in full (never `curl | grep -q`: under pipefail grep exits early
# and curl fails writing the rest). Retries while the server starts.
get() {
  local url=$1 attempt
  shift
  for attempt in {1..45}; do
    if curl -fsS --max-time 10 "$@" "$url"; then return 0; fi
    sleep 1
  done
  return 1
}

status_of() { curl -s -o /dev/null -w '%{http_code}' --max-time 10 "$@"; }

# /healthz must report this exact release.
#   check_health BASE_URL COMMIT [CURL_OPTION...]
check_health() {
  local base=$1 commit=$2 body
  shift 2
  body=$(get "$base/healthz" "$@") || die "$base/healthz did not answer 200"
  [[ $body == "{\"status\":\"ok\",\"revision\":\"$commit\"}" ]] \
    || die "$base/healthz answered $body, expected revision $commit"
}

# The site's own smoke check of the Node server, the same for the candidate,
# the live port and (with --resolve options) the public URL through Caddy:
# main routes, prerendered assets, a 404.
#   smoke_app BASE_URL [CURL_OPTION...]
smoke_app() {
  local base=$1 home path
  shift
  home=$(get "$base/" "$@") || die "$base/ failed"
  [[ $home == *'Rust From The Ground Up'* ]] || die "$base/ lacks the site title"
  for path in \
    /lessons \
    /parts/2 \
    /lessons/01-hello-world \
    /lessons/64-capstone-key-value-store \
    /setup \
    /privacy \
    /about \
    /glossary \
    /sitemap.xml \
    /robots.txt \
    /search-index.json \
    /og/site.png \
    /og/01-hello-world.png \
    /downloads/01-hello-world.zip; do
    [[ $(status_of "$@" "$base$path") == 200 ]] || die "$base$path did not answer 200"
  done
  [[ $(status_of "$@" "$base/no-such-page") == 404 ]] || die "$base/no-such-page is not a 404"
}

# What the public sees, through the local Caddy with the real hostname and
# certificate: the same app checks plus what only Caddy does (headers, the
# lesson files' Content-Type, the zip download, the www redirect).
smoke_public() {
  local commit=$1 resolve=(--resolve "$HOST:443:127.0.0.1" --resolve "www.$HOST:443:127.0.0.1")
  local base=https://$HOST live lesson_type zip_type headers
  check_health "$base" "$commit" "${resolve[@]}"
  smoke_app "$base" "${resolve[@]}"
  live=$(get "$base/version.txt" "${resolve[@]}") || die 'version.txt failed through Caddy'
  [[ $live == "$commit" ]] || die "live version.txt is $live, expected $commit"
  headers=$(curl -fsS -D - -o /dev/null --max-time 10 "${resolve[@]}" "$base/") || die 'headers failed through Caddy'
  [[ ${headers,,} == *'strict-transport-security:'* && ${headers,,} == *'x-content-type-options: nosniff'* ]] \
    || die 'security headers missing through Caddy'
  [[ $(status_of "${resolve[@]}" "https://www.$HOST/") == 301 ]] || die 'www does not redirect to the apex'
  # Lesson source files open as UTF-8 text in the browser (Caddy serves them from disk).
  lesson_type=$(curl -fsS -o /dev/null -w '%{content_type}' --max-time 10 "${resolve[@]}" "$base/lessons/01-hello-world/files/src/main.rs") || die 'lesson file download failed through Caddy'
  [[ $lesson_type == 'text/plain; charset=utf-8' ]] || die "lesson file through Caddy has Content-Type $lesson_type"
  zip_type=$(curl -fsS -o /dev/null -w '%{content_type}' --max-time 10 "${resolve[@]}" "$base/downloads/rust-from-the-ground-up.zip") || die 'course zip download failed through Caddy'
  [[ $zip_type == 'application/zip' ]] || die "course zip through Caddy has Content-Type $zip_type"
}
