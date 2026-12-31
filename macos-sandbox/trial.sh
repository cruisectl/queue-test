#!/bin/bash
# What is still open about the sandbox of macOS. It is only for GitHub's own Macs, not for
# the computer of anybody. It uses made-up values and files below /private/tmp.
set -u
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "This only runs on GitHub's Macs."; exit 2; }
here=$(cd "$(dirname "$0")" && pwd -P)
all=$(mktemp -d /private/tmp/cruisectl-trial.XXXXXX)
mkdir -p "$all"/{work,temp,home,outside}
helper=
began=$(date '+%Y-%m-%d %H:%M:%S')
trap '[ -n "$helper" ] && kill "$helper" 2>/dev/null; rm -rf "$all"' EXIT

cc=$(xcrun -f cc); git=$(xcrun -f git); python=$(xcrun -f python3); sdk=$(xcrun --show-sdk-path)
look="$all/home/look"
# The compiler and Git are in the app, or in /Library/Developer.
xcode=$(xcode-select -p); case $xcode in *.app/*) xcode="${xcode%%.app/*}.app" ;; esac
"$cc" -isysroot "$sdk" "$here/look.c" -o "$look" || exit 1
# The program of "somebody else". Of programs of the system, macOS hides the variables, so
# it has to be one of our own.
echo '#include <unistd.h>
int main(void) { sleep(600); return 0; }' >"$all/outside/other.c"
"$cc" -isysroot "$sdk" "$all/outside/other.c" -o "$all/outside/other" || exit 1
MADE_UP_TOKEN=made-up-variable "$all/outside/other" made-up-argument <"$all/outside/other.c" & helper=$!
sleep 1

inside() {
    (cd "$all/work" && exec /usr/bin/env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin HOME="$all/home" \
        TMPDIR="$all/temp" /usr/bin/sandbox-exec -f "$here/agent.sb" -D WORK="$all/work" \
        -D TEMP="$all/temp" -D HOME="$all/home" -D PORT=9 -D XCODE="$xcode" -D PROGRAM="${program:-/usr}" \
        /usr/bin/perl -e 'alarm 60; exec @ARGV or die' "$@") 2>&1 </dev/null
}
outside() { /usr/bin/perl -e 'alarm 60; exec @ARGV or die' "$@" 2>&1 </dev/null; }

bad=0
show() { echo "$1" | tail -1 | cut -c1-150; }
# "may" or "never", what it is, and the command.
check() {
    local wanted=$1 what=$2 said; shift 2
    said=$("$@" 2>&1); local code=$?
    local can=never; [ $code -eq 0 ] && can=may
    local mark=ok; [ $can = "$wanted" ] || { mark=DIFFERENT; bad=$((bad + 1)); }
    printf '%-9s %-5s %s [%s] %s\n' "$mark" "$can" "$what" "$code" "$(show "$said")"
}
# Has to work outside and not inside. If it doesn't work outside, the rest proves nothing.
hidden() {
    local what=$1 said; shift
    if said=$(outside "$@"); then
        check never "$what" inside "$@"
    else
        bad=$((bad + 1))
        printf '%-9s %-5s %s: %s\n' "NO PROOF" "" "$what doesn't work outside either" "$(show "$said")"
    fi
}

sw_vers; csrutil status
echo; echo "== What a program can learn about others of the user"
for way in arguments variables arguments-old variables-old list-sysctl list-libproc path folder \
    files names-of-files; do
    hidden "$way" "$look" "$way" "$helper"
done

echo; echo "== Services that lead to other apps, logins and the clipboard"
for name in com.apple.coreservices.appleevents com.apple.coreservices.launchservicesd \
    com.apple.pasteboard.1 com.apple.SecurityServer com.apple.securityd.xpc com.apple.tccd \
    com.apple.windowserver.active com.apple.cfprefsd.agent; do
    hidden "$name" "$look" service "$name"
done
hidden "the name of the disk, from the Finder" /usr/bin/osascript -e \
    'tell application id "com.apple.finder" to «class pnam» of «class sdsk»'

echo; echo "== What agents need"
check may "the number of processors" inside /usr/sbin/sysctl -n hw.ncpu
check may "Git" inside /bin/sh -c "'$git' init -q repo && cd repo && echo x >a &&
    '$git' add a && '$git' -c user.name=x -c user.email=x commit -q -m x"
check may "a compiler" inside /bin/sh -c "echo 'int main(void){return 0;}' >a.c && '$cc' \
    -isysroot '$sdk' a.c -o a.out && ./a.out"
if file=$(command -v node); then
    file=$("$python" -c 'import os,sys; print(os.path.realpath(sys.argv[1]))' "$file")
    program=$(dirname "$file") check may "Node starts others" inside "$file" -e \
        'console.log(require("os").cpus().length, require("child_process").execFileSync("/bin/echo",["fine"])+"")'
fi

echo; echo "== A terminal of its own, first without the sandbox"
check may "without: our own program" outside "$look" terminal
check may "without: script" outside /usr/bin/script -q /dev/null /bin/sh -c 'tty; stty size; echo fine'
check may "our own program" inside "$look" terminal
check may "Python only opens one" inside "$python" -c 'import pty; pty.openpty()'
check may "script" inside /usr/bin/script -q /dev/null /bin/sh -c 'tty; stty size; echo fine'
# One in another window, which the program must not reach.
other='import os,pty,sys,time; a,b=pty.openpty(); print(os.ttyname(b),flush=True); time.sleep(200)'
"$python" -c "$other" >"$all/outside/tty" & window=$!
sleep 2; tty=$(cat "$all/outside/tty")
hidden "write to the terminal of another window" /bin/sh -c "echo x >$tty"
kill "$window"

echo; echo "== What the system refused or killed meanwhile"
sudo -n log show --start "$began" --style compact --predicate \
    'sender == "Sandbox" OR eventMessage CONTAINS "SIGKILL" OR eventMessage CONTAINS "CODESIGNING"' 2>&1 |
    grep -oE '(deny\([0-9]+\) .*|.*(SIGKILL|CODESIGNING).*)' | cut -c1-160 | sort | uniq -c | sort -rn | head -60

echo; echo "$bad different from what we want"
