#!/bin/bash
# refuse.sh: 증명이 빈말이 아닌지 본다. proof/broken의 줄마다 코드를 한 곳 망가뜨려, 증명기가 바로 그 함수에서 거부해야 한다.
# 줄은 모듈@@원래@@망가진 것@@함수. JOBS(기본 3)개씩 함께 돈다.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/refuse.XXXXXX")
trap 'rm -rf "$work"' EXIT
one() {
  local line=$1 n=$2 module from to name rest
  module=${line%%@@*} rest=${line#*@@} from=${rest%%@@*} rest=${rest#*@@} to=${rest%%@@*} name=${rest##*@@}
  if CRATE=$work/$n MODULE=$module FROM=$from TO=$to THREADS=3 bash "$here/tools/prove.sh" > "$work/$n.log" 2>&1; then
    echo "실패: $name은 '$to'여도 증명된다"; return 1
  fi
  if perl "$here/proof/failed.pl" "$work/$n.log" "$work/$n/theory/proofs" 2> "$work/$n.why" | grep -qE "^$module-$name(-|\$)"; then
    echo "거부됨: $name '$to'"
  else
    echo "실패: $name '$to'는 다른 까닭으로 막혔다"; cat "$work/$n.why"; tail -5 "$work/$n.log"; return 1
  fi
}
n=0 failed=0 jobs=()
finish() { for j in ${jobs[@]+"${jobs[@]}"}; do wait "$j" || failed=1; done; jobs=(); }
while IFS= read -r line; do
  n=$((n + 1)); one "$line" $n & jobs+=($!)
  [ ${#jobs[@]} -lt "${JOBS:-3}" ] || finish
done < "$here/proof/broken"
finish
exit $failed
