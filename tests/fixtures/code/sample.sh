#!/usr/bin/env bash
set -euo pipefail

readonly ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

log() {
  printf '[%s] %s\n' "$(date +%H:%M:%S)" "$*"
}

main() {
  local files=("$@")
  if [[ ${#files[@]} -eq 0 ]]; then
    log "没有参数：用法 ./demo.sh <file...>"
    return 1
  fi
  for file in "${files[@]}"; do
    log "打开 ${ROOT}/${file}"
  done
}

main "$@"
