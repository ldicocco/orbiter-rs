#!/bin/sh
# Copies the working tree to another machine over SSH and tests it there, for example in a
# virtual machine with Linux:
#
#     tools/test_on.sh user@host            the crates without a window, and the examples
#     tools/test_on.sh user@host --window   also the renderer, and a picture of the simulator
#
# If there is a folder data/, the files of the original that the tests read go along (340 MB,
# and 210 MB of sounds if they are there).
# The other machine needs rustup, Python 3 and rsync, and for --window the packages of
# Volume 1, Appendix A. Everything stays in the folder ~/orbiter-rs-test.
set -eu

host=${1:?usage: tools/test_on.sh user@host [--window]}
window=${2:-}
cd "$(dirname "$0")/.."

rsync -a --delete \
    --exclude target --exclude upstream --exclude data --exclude .git \
    --exclude planning --exclude '*.pdf' \
    ./ "$host:orbiter-rs-test/"

if [ -d data ]; then
    rsync -a data/Config data/Flights data/GravityModels data/Meshes data/Scenarios \
        data/Script data/Textures data/Textures2 "$host:orbiter-rs-test/data/"
fi
# The recorded sounds are a link into upstream/, which stays here.
if [ -d data/XRSound ]; then
    rsync -aL --delete data/XRSound "$host:orbiter-rs-test/data/"
fi

# Without debug information the build takes much less space, which virtual machines lack.
ssh "$host" 'cat > /tmp/orbiter-rs-test.sh && sh /tmp/orbiter-rs-test.sh' <<REMOTE
set -eu
cd ~/orbiter-rs-test
export PATH="\$HOME/.cargo/bin:\$PATH" CARGO_PROFILE_DEV_DEBUG=0
uname -sm
cargo test -q -p orbiter-core -p orbiter-golden -p orbiter-sim -p orbiter-extras \\
    -p orbiter-script -p 'volume-*'
if [ -d data ]; then
    sounds=\$([ -d data/XRSound ] || echo "--skip every_sound")
    cargo test -q -p orbiter-core -p orbiter-sim -- --ignored \$sounds
    cargo test -q -p orbiter-script --test originals --test ships -- --ignored
    cargo test -q -p volume-2 --lib -- --ignored
fi
python3 tools/run_examples.py --patience 4
if [ "$window" = --window ]; then
    cargo test -q -p orbiter-view -p orbiter-app -p cricket
    # The session of the person who is logged in, so that a window can open.
    export XDG_RUNTIME_DIR=/run/user/\$(id -u) WAYLAND_DISPLAY=wayland-0
    # Virtual machines often render in software: allow it time.
    python3 tools/screenshot.py --name linux --out linux.png --timeout 600 -- \
        --data "\$PWD/data" --look-at Saturn
fi
REMOTE

if [ "$window" = --window ]; then
    mkdir -p target
    rsync "$host:orbiter-rs-test/linux.png" target/linux.png
    echo "the picture is target/linux.png"
fi
