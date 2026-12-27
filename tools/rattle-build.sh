#!/bin/bash
# rattle-build.sh OUT [OPTION]...: 라이브러리와 jd를 Rattle로 컴파일한다(증명 없이, macOS arm64). 옵션은 build.sh의 것(--unproved-o3 등).
# RATTLE_HOME(기본 target/rattle)에 bin/rattle, share/rattle/<라이브러리>, source/<컴파일러 저장소>가 있다.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
home=${RATTLE_HOME:-$here/target/rattle}
out=$1
shift
mkdir -p "$home/work"
printf 'jangdan_seq %s core access alloc os std\njd %s jangdan_seq core access alloc os std\n' \
  "$here/src/lib.rs" "$here/src/bin/jd.rs" > "$home/work/crates"
RATTLE_BIN=$home/bin/rattle RATTLE_STORE=$home/store \
  bash "$home/source/rattle/tools/rattle-mac/build.sh" "$home/work/crates" -o "$out" --work "$home/work/$(basename "$out")" "$@"
