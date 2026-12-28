export CARGO_TARGET_DIR=/tmp/claude-1000/s/079682529310/scratchpad/tultra CARGO_INCREMENTAL=0
nice -n 19 taskset -c 8-15 cargo "$@"
