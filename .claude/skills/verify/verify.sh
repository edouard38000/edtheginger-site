#!/usr/bin/env bash
# verify: check a change to edtheginger-site for real. See SKILL.md next to it.
#   bash .claude/skills/verify/verify.sh [check] [site]   (no stage: both)
# Shell, not Rust: it only glues zola, just, curl, jq and agent-browser together.
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
cd "$root" || exit 1
limit=${VERIFY_TIME_LIMIT:-1200}
start=$SECONDS
pass=0 fail=0 skip=0
out=()

record() { # status what detail
  out+=("$1 $2: $3")
  case $1 in PASS) pass=$((pass + 1)) ;; FAIL) fail=$((fail + 1)) ;; SKIP) skip=$((skip + 1)) ;; esac
  printf '%s %s: %s\n' "$1" "$2" "$3" >&2
}

# Run a command with a time limit that kills its whole process group (macOS has no timeout).
# The command gets its own process group, with stdin from /dev/null so that background
# group never touches the terminal (ffmpeg would stop on SIGTTOU). perl stays in ours, so
# Ctrl-C (or a TERM/HUP to our group) reaches perl, which kills the command's group and
# then dies of the same signal so bash stops too. A death by signal is a failure.
limited() {
  perl -e '$t=shift; $p=fork; if(!$p){setpgrp(0,0); open STDIN, "<", "/dev/null"; exec @ARGV; exit 127}
    sub stop { kill 9, -$p; kill 9, $p }
    for my $s (qw(INT TERM HUP)) { $SIG{$s}=sub{ stop(); $SIG{$s}="DEFAULT"; kill $s, $$ } }
    $SIG{ALRM}=sub{ stop(); exit 124 }; alarm $t;
    waitpid($p,0); exit($? & 127 ? 128 + ($? & 127) : $? >> 8)' "$limit" "$@"
}

# No connection or name lookup leaves the machine; loopback still works.
mac_profile='(version 1)(allow default)(deny network-outbound (remote ip))(deny network-outbound (literal "/private/var/run/mDNSResponder"))(allow network-outbound (remote ip "localhost:*"))'
sandbox=()
if [[ $(uname) == Darwin ]] && command -v sandbox-exec >/dev/null; then
  sandbox=(sandbox-exec -p "$mac_profile")
elif command -v unshare >/dev/null; then
  sandbox=(unshare --user --map-current-user --net --keep-caps sh -c 'ip link set lo up 2>/dev/null; exec "$@"' sh)
fi
[[ ${#sandbox[@]} -gt 0 ]] && ! "${sandbox[@]}" true 2>/dev/null && sandbox=()

stage_check() {
  local log="$tmp/check.log"
  local rc=0
  limited just check >"$log" 2>&1 || rc=$?
  if [[ $rc -eq 0 ]]; then
    record PASS "just check" "fmt, clippy, tests, Clip test and the real site build: $(grep -c '^test result: ok' "$log") test suites ok; $(grep -E '^Done in' "$log" | tail -1)"
  else
    tail -40 "$log" >&2
    record FAIL "just check" "exit $rc$([[ $rc -eq 124 ]] && echo ', time limit') (last lines above)"
  fi
}

# The browser part, run inside the network sandbox by stage_site.
inside() {
  local site=$1 port=$2 base="http://127.0.0.1:$2"
  session=$3 # global: the EXIT trap reads it after this function returns
  export AGENT_BROWSER_ARGS="--no-sandbox" # Chrome's own sandbox cannot start inside sandbox-exec or a namespace
  ab() { agent-browser --session "$session" --json "$@"; }
  python3 -m http.server "$port" --bind 127.0.0.1 -d "$site" >/dev/null 2>&1 &
  server=$!
  trap 'agent-browser --session "$session" close >/dev/null 2>&1; kill "$server" 2>/dev/null; wait "$server" 2>/dev/null' EXIT
  local up=no
  for _ in $(seq 50); do curl -sf -o /dev/null "$base/" && up=yes && break; sleep 0.1; done
  if [[ $up == no ]]; then
    printf 'FAIL\tnetwork sandbox\tthe site server on 127.0.0.1:%s never answered (no loopback?)\n' "$port"
    return
  fi

  if curl -s -m 5 -o /dev/null https://1.1.1.1 || curl -s -m 5 -o /dev/null https://example.com; then
    printf 'FAIL\tnetwork sandbox\tcurl reached 1.1.1.1 or example.com from inside\n'
    return
  fi
  printf 'PASS\tnetwork sandbox\t%s; curl to 1.1.1.1 and example.com fail, loopback serves the site\n' "$SANDBOX_HOW"

  local refs pages path data info bad
  refs="$(dirname "$site")/refs" # in the outer run's temp dir, which its EXIT trap removes
  pages=$(cd "$site" && find . -name index.html | sed -e 's#^\.##' -e 's#index\.html$##' | sort)
  if ! grep -qx / <<<"$pages"; then
    printf 'FAIL\tpages\tthe build has no home page (index.html)\n'
    return
  fi
  ab set viewport 390 844 >/dev/null # most visitors come from a phone
  for path in $pages; do
    ab network requests --clear >/dev/null
    ab errors --clear >/dev/null
    if ! ab open "$base$path" >/dev/null 2>&1; then
      printf '%s\t%s\t%s\n' FAIL "page $path" "the browser could not open it"
      continue
    fi
    ab wait --load load >/dev/null 2>&1
    data=$(ab eval --stdin <"$here/page.js" | jq -c '.data.result | objects | select(has("title") and has("refs") and has("broken"))')
    if [[ -z $data ]]; then
      printf '%s\t%s\t%s\n' FAIL "page $path" "the page check script returned nothing usable"
      continue
    fi
    info=$(jq -r '"\(.title), h1 \(.h1[0:40]), \(.css) CSS rules, \(.images) images" | gsub("\\s+"; " ")' <<<"$data")
    jq -r '.refs[] | select(.local) | .url' <<<"$data" >>"$refs"
    bad=$(
      jq -r '(if .title == "" then "no title" else empty end),
             (if .h1 == "" then "no h1" else empty end),
             (if .css == 0 then "no stylesheet applied" else empty end),
             (if .sideways > 0 then "scrolls sideways by \(.sideways) px on a phone" else empty end),
             (.cut[] | "cut off on a phone: \(.)"),
             (.small[]),
             (.broken[] | "broken image \(.)"),
             (.refs[] | select(.kind == "asset" and (.local | not)) | "external asset \(.url)")' <<<"$data"
      ab network requests | jq -r --arg b "$base/" '(.data.requests // error("no request log"))[]
             | select(.url != $b + "favicon.ico") # asked for by the browser itself, named by no page
             | if (.url | startswith($b) | not) and (.url | test("^(data|blob):") | not) then "reached out to \(.url)"
               elif (.status // 0) >= 400 then "\(.status) \(.url)" else empty end'
      ab errors | jq -r '(.data.errors // error("no error log"))[] | "JS error: \(.text // .message // .)"'
    ) 2>&1 # a jq error (an unexpected log shape) lands in $bad and fails the page
    if [[ -n $bad ]]; then printf '%s\t%s\t%s\n' FAIL "page $path" "$(paste -sd ';' - <<<"$bad")"; else printf '%s\t%s\t%s\n' PASS "page $path" "$info"; fi
  done

  # What a visitor comes to do, on a phone: sign up, see a year's bill, take the email for a
  # partnership. The network is cut off, so this signup is the one whose server does not answer.
  local want got
  ab open "$base/" >/dev/null
  ab wait --load load >/dev/null 2>&1
  ab fill ".hero .ask__input" "someone@example.com" >/dev/null
  ab click ".hero .ask__button" >/dev/null
  ab wait ".hero .ask[data-answer]" >/dev/null 2>&1
  want="unavailable | someone@example.com | The signup isn't answering right now."
  got=$(ab eval '(f => [f.dataset.answer, f.email.value, f.querySelector(".ask__status").innerText].join(" | "))(document.querySelector(".hero .ask"))' |
    jq -r '.data.result // empty')
  if [[ $got == "$want"* ]]; then
    printf '%s\t%s\t%s\n' PASS "signup, server off" "$got"
  else
    printf '%s\t%s\t%s\n' FAIL "signup, server off" "showed '$got'"
  fi

  want=$(sed -nE '/^\[extra\.dock\]/,/^\[/s/^email = "(.*)"/\1/p' config.toml)
  ab click "#partnerships [data-copy-text]" >/dev/null
  sleep 0.3
  got=$(ab eval '(s => [s.querySelector("a[href^=\"mailto:\"]").innerText, s.querySelector("[data-copy-text]").dataset.copyText, s.querySelector("[data-copy-text]").innerText].join(" | "))(document.querySelector("#partnerships"))' |
    jq -r '.data.result // empty')
  if [[ -n $want && $got == "$want | $want | Copied" ]]; then
    printf '%s\t%s\t%s\n' PASS "partnership email" "$got"
  else
    printf '%s\t%s\t%s\n' FAIL "partnership email" "showed '$got', config.toml says '$want'"
  fi

  # The bill of the first priced app in each currency, added up here from data/paid-apps.toml.
  data=$(python3 "$here/bill.py" data/paid-apps.toml) || data='{}'
  ab open "$base/alternatives/" >/dev/null
  ab wait --load load >/dev/null 2>&1
  got=$(ab eval "(names => { for (const n of names) [...document.querySelectorAll('.sub__box')].find(b => b.closest('[data-app]').querySelector('.sub__name').innerText.trim() === n).click(); return document.querySelector('[data-savings-total]').innerText })($(jq -c '.names' <<<"$data"))" |
    jq -r '.data.result // empty')
  want=$(jq -r '.total // empty' <<<"$data")
  if [[ -n $want && $got == "$want" ]]; then
    printf '%s\t%s\t%s\n' PASS "savings total" "$(jq -r '.names | join(" + ")' <<<"$data") = $got a year"
  else
    printf '%s\t%s\t%s\n' FAIL "savings total" "showed '$got', data/paid-apps.toml adds up to '$want'"
  fi

  # The phone's menu closes behind the visitor, also for a place on the page they are on.
  ab open "$base/" >/dev/null
  ab wait --load load >/dev/null 2>&1
  ab click ".panel__menu" >/dev/null
  ab click ".panel__pages a[href\$='#partnerships']" >/dev/null
  sleep 0.5
  got=$(ab eval '[document.querySelector("#pages").matches(":popover-open") ? "open" : "closed", location.hash].join(" ")' | jq -r '.data.result // empty')
  if [[ $got == "closed #partnerships" ]]; then
    printf '%s\t%s\t%s\n' PASS "phone menu" "closed on #partnerships"
  else
    printf '%s\t%s\t%s\n' FAIL "phone menu" "after Partnerships: '$got'"
  fi

  # A visitor who stopped the grain still gets the titles, on the next page too.
  ab eval 'document.querySelector("#grain").click()' >/dev/null
  ab open "$base/daily/" >/dev/null
  ab wait --load load >/dev/null 2>&1
  sleep 2
  got=$(ab eval '[document.documentElement.classList.contains("calm") ? "calm" : "moving", ...[...document.querySelectorAll("h1 .hook span, h1.hook span")].map(s => getComputedStyle(s).maskImage)].join(" ")' | jq -r '.data.result // empty')
  ab eval 'localStorage.removeItem("grain")' >/dev/null
  if [[ $got == "calm none none" ]]; then
    printf '%s\t%s\t%s\n' PASS "grain stopped" "the next page's title is written in full"
  else
    printf '%s\t%s\t%s\n' FAIL "grain stopped" "the next page's title: '$got'"
  fi

  # On a tablet held upright the bill stands above the panel, not under it.
  ab set viewport 834 1194 >/dev/null
  ab open "$base/alternatives/" >/dev/null
  ab wait --load load >/dev/null 2>&1
  got=$(ab eval '[document.querySelector("#bill"), document.querySelector(".panel")].map(e => e.getBoundingClientRect()).reduce((bill, panel) => bill.bottom <= panel.top + 1 ? "above" : `${bill.bottom} under ${panel.top}`)' | jq -r '.data.result // empty')
  if [[ $got == above ]]; then
    printf '%s\t%s\t%s\n' PASS "bill on a tablet" "above the panel"
  else
    printf '%s\t%s\t%s\n' FAIL "bill on a tablet" "$got"
  fi

  # Drive the panel on a computer: from the home page, click each link and land on its page.
  ab set viewport 1440 900 >/dev/null
  local link name heading snap ref url
  for link in "Ed's Daily:/daily/:Ed's Daily" "Free tools:/alternatives/:Cancel the subscription" \
    "Playbooks:/playbooks/:playbooks" "Real or BS:/real-or-bs/:Real or BS" "Videos:/videos/:videos"; do
    IFS=: read -r name path heading <<<"$link"
    ab open "$base/" >/dev/null
    snap=$(ab snapshot -i | jq -r '.data.snapshot // empty')
    ref=$(grep -m1 -F "link \"$name\"" <<<"$snap" | grep -oE 'ref=e[0-9]+' | cut -d= -f2)
    if [[ -z $ref ]]; then printf '%s\t%s\t%s\n' FAIL "nav $name" "no such link on the home page"; continue; fi
    ab click "@$ref" >/dev/null
    ab wait --load load >/dev/null 2>&1
    url=$(ab get url | jq -r '.data.url // empty')
    got=$(ab eval 'document.querySelector("h1").innerText.replace(/\s+/g, " ").trim()' | jq -r '.data.result // empty')
    if [[ $url == "$base$path" ]] && grep -qiF "$heading" <<<"$got"; then
      printf '%s\t%s\t%s\n' PASS "nav $name" "home -> click -> $path, \"$got\""
    else
      printf '%s\t%s\t%s\n' FAIL "nav $name" "landed on '$url', \"$got\""
    fi
  done

  # The email's "Copy prompt" button: the repo in the address ends up in the prompt, "Back to top"
  # leaves it there, and Copy says so.
  ab open "$base/daily/install/#owner/repo.name" >/dev/null
  ab wait --load load >/dev/null 2>&1
  ab click ".site-footer a[href='#main']" >/dev/null
  ab click "[data-copy]" >/dev/null
  data=$(ab eval 'document.querySelector(".pb-prompt__text").textContent.trim() + " | " + document.querySelector("[data-copy]").textContent' |
    jq -r '.data.result // empty')
  if [[ $data == "Install https://github.com/owner/repo.name for me."*"| Copied" ]]; then
    printf '%s\t%s\t%s\n' PASS "install page" "#owner/repo.name -> $data"
  else
    printf '%s\t%s\t%s\n' FAIL "install page" "showed '$data'"
  fi

  # Every internal link and asset the pages name answers 200.
  local n=0 missing=()
  while read -r url; do
    n=$((n + 1))
    [[ $(curl -s -o /dev/null -w '%{http_code}' "$url") == 200 ]] || missing+=("$url")
  done < <(sort -u "$refs")
  rm -f "$refs"
  if [[ $n -eq 0 ]]; then
    printf '%s\t%s\t%s\n' FAIL "internal links and assets" "the pages named no internal URL"
  elif [[ ${#missing[@]} -eq 0 ]]; then
    printf '%s\t%s\t%s\n' PASS "internal links and assets" "$n distinct URLs, all 200"
  else
    printf '%s\t%s\t%s\n' FAIL "internal links and assets" "${#missing[@]} of $n not 200: ${missing[*]:0:10}"
  fi
  printf 'DONE\n'
}

stage_site() {
  if [[ ${#sandbox[@]} -eq 0 ]]; then
    record SKIP site "this host can't cut the network off (no sandbox-exec or unshare)"
    return
  fi
  if ! command -v agent-browser >/dev/null; then
    record SKIP site "agent-browser is not installed here; the build is checked by just check"
    return
  fi
  local port how
  port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
  how=$([[ $(uname) == Darwin ]] && echo sandbox-exec || echo "a network namespace")
  if ! limited "${sandbox[@]}" zola build --base-url "http://127.0.0.1:$port" --output-dir "$tmp/public" >"$tmp/build.log" 2>&1; then
    tail -20 "$tmp/build.log" >&2
    record FAIL "site build" "zola build failed offline"
    return
  fi
  record PASS "site build" "zola build offline ($how): $(grep -oE 'Creating .*' "$tmp/build.log")"
  local finished=no status what detail
  while IFS=$'\t' read -r status what detail; do
    if [[ $status == DONE ]]; then finished=yes; else record "$status" "$what" "$detail"; fi
  done < <(SANDBOX_HOW=$how limited "${sandbox[@]}" bash "$here/verify.sh" --inside "$tmp/public" "$port" "verify-$$")
  [[ $finished == yes ]] || record FAIL "browser checks" "did not finish (time limit, crash or an early stop above)"
}

if [[ ${1:-} == --inside ]]; then
  shift
  inside "$@"
  exit 0
fi

# One temp dir for the run. The EXIT trap also runs when Ctrl-C stops the run, and then
# the inner browser run's own cleanup is skipped (limited kills it with signal 9).
tmp=$(mktemp -d)
trap 'agent-browser --session "verify-$$" close >/dev/null 2>&1; rm -rf "$tmp"' EXIT
stages=("$@")
[[ ${#stages[@]} -eq 0 ]] && stages=(check site)
head_before=$(git rev-parse HEAD)
status_before=$(git status --porcelain)
for s in "${stages[@]}"; do
  case $s in
    check) stage_check ;;
    site) stage_site ;;
    *) echo "unknown stage: $s (stages: check site)" >&2; exit 2 ;;
  esac
done
if [[ $(git rev-parse HEAD) == "$head_before" && $(git status --porcelain) == "$status_before" ]]; then
  record PASS "checkout untouched" "HEAD and git status identical before and after"
else
  record FAIL "checkout untouched" "HEAD or git status changed during the run"
fi

result=PASS
[[ $skip -gt 0 ]] && result=INCOMPLETE # a skip is never a pass
[[ $fail -gt 0 ]] && result=FAIL
echo
echo "---- paste into the pull request's Evidence ----"
echo '```'
echo "verify (.claude/skills/verify) on edtheginger-site @ $(git rev-parse --short HEAD) ($(git rev-parse --abbrev-ref HEAD)), $(uname), $(date -u +%Y-%m-%dT%H:%M:%SZ)"
printf '%s\n' "${out[@]}"
echo "Result: $result ($pass passed, $fail failed, $skip skipped; stages: ${stages[*]}) in $((SECONDS - start))s"
echo '```'
[[ $result == PASS ]]
