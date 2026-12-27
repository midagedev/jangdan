#!/bin/bash
# prove.sh [MODULE...]: src/의 이론 모듈(기본: harmony rhythm)이 proof/의 계약을 지키는지 Rattle의 증명기로 검사한다.
#   모든 함수가 패닉하지 않고(넘침도 패닉이다) 끝난다는 것도 함께 증명한다. 소스는 rustc가 컴파일하는 그대로이고, weave.pl이
#   복사본에 계약을 끼운다. 표준 라이브러리의 계약은 증명하지 않고 믿는다.
# ONLY=PREFIX prove.sh: 쓰는 도중에, 이름이 그렇게 시작하는 함수의 남은 목표만 보인다. 증명이 아니다.
# RATTLE_HOME(기본 target/rattle)에 bin/rattle과 source/(같은 커밋의 컴파일러 저장소)가 있어야 한다.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
home=${RATTLE_HOME:-$here/target/rattle}
rattle=$home/bin/rattle
[ $# -gt 0 ] || set -- harmony rhythm
at=$home/prove
crate=${CRATE:-$at}/theory
mkdir -p "$at" "$(dirname "$crate")"

# 컴파일러 대신 불려서, 라이브러리 자체의 증명은 건너뛴다.
new=$at/assuming.$$
cat > "$new" << END
#!/bin/bash
# $(shasum -a 256 "$rattle" | cut -d ' ' -f 1)
case " core global heap alloc os access std " in *" \$3 "*) case \$1 in theorem | typing)
  while [ "\$1" != --output ]; do shift; done
  : > "\$2"; exit 0 ;;
esac ;; esac
[ "\$1.\$3" != theorem.theory ] || [ -z "\${ONLY-}" ] || set -- "\$@" --trial --only "\$ONLY"
exec "$rattle" "\$@"
END
chmod +x "$new"
cmp -s "$new" "$at/assuming" && rm "$new" || mv -f "$new" "$at/assuming"

rm -rf "$crate" "$crate.work"
mkdir -p "$crate/src"
cp -R "$here/proof/proofs" "$here/proof/specs" "$here/proof/BUILD.bazel" "$crate/"
{ echo '#![total]'; for module; do echo "pub mod $module;"; done; } > "$crate/src/lib.rt"
for module; do
  change=()
  [ "${MODULE-}" != "$module" ] || change=("$FROM" "$TO") # refuse.sh가 한 곳을 망가뜨린다
  perl "$here/proof/weave.pl" "$here/src/$module.rs" "$here/proof/contracts/$module" ${change[@]+"${change[@]}"} > "$crate/src/$module.rt"
done
cache=$at/cache
if [ -n "${CRATE-}" ]; then # 함께 도는 것끼리 캐시 자물쇠를 기다리지 않게, 이미 읽은 라이브러리를 고리로만 건다
  cache=$CRATE/cache
  mkdir -p "$cache/crates"
  ln -sf "$at"/cache/logic-* "$cache/"
  ln -sf "$at"/cache/crates/* "$cache/crates/"
fi
"$home/source/rattle/tools/prove/rattle-prove" --source "$home/source/rattle" --rattle "$at/assuming" --cache "$cache" --key-cache "$at/cache" \
  --threads "${THREADS:-6}" --work "$crate.work" --prove-only "theory=$crate,std"
[ -s "$crate.work/theory.theorem" ] && [ -s "$crate.work/theory.done" ] || { echo "prove.sh: 정리가 안 나왔다" >&2; exit 1; }
[ -n "${ONLY-}" ] || echo "증명됨(라이브러리의 계약을 믿고): $*"
