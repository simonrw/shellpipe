#"/usr/bin/env bash

set -euo pipefail

cat test.sh | cargo run -q | wc -l
