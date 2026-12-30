#!/bin/bash
# RT-n1170 black-box probes v2 — the BUILD ops run from the TREE (the live-tree fixture IS the promise sheet's own posture: "the OFFLINE builder over the live tree"); the VERIFY ops run from the adversary dir (the artifact is the only input).
cd /tmp/rt1170/work
MLOG=/home/z/my-project/wt-main/target/debug/mlog
TREE=/home/z/my-project/wt-main
P=pocs
build(){ (cd $TREE && $MLOG audit evidence build --out /tmp/rt1170/work/$1 "${@:2}") ; echo "EXIT:$?" ; }
verify(){ (cd /tmp/rt1170/work && $MLOG audit evidence verify "$1" "${@:2}") ; echo "EXIT:$?" ; }
echo "\$ (cd TREE) mlog audit evidence build --out ..." 

echo "=== p01 build happy (P6) predicted: exit 0, artifact carries the header marker ==="
build pocs/p01_pkg.txt
head -2 /tmp/rt1170/work/pocs/p01_pkg.txt

echo "=== p02 double build byte-identity (P1) predicted: cmp clean (incl. after sleep 2) ==="
build pocs/p02a.txt
sleep 2
build pocs/p02b.txt
cmp $P/p02a.txt $P/p02b.txt && echo "CMP: byte-identical" ; echo "EXIT_CMP:$?"

echo "=== p03 wall-clock grep (P1) predicted: no wall-clock tokens in the body ==="
grep -cE "2026-12-3[01]|UTC|timestamp|now\(\)" $P/p02a.txt ; echo "EXIT_GREP:$? (1 = no match = clean)"
grep -o "commit_sha: [0-9a-f]*" $P/p02a.txt

echo "=== p04 verify happy (P5/P8) predicted: exit 0 VERIFY OK ==="
verify $P/p01_pkg.txt

echo "=== p05 tampered fact byte (P5) predicted: exit 1 DIGEST PIN diverges ==="
python3 - <<'PY'
t=open('pocs/p01_pkg.txt',encoding='utf-8').read()
t2=t.replace("442147839441466715799120","442147839441466715799121",1)
assert t2!=t
open('pocs/p05_tampered.txt','w',encoding='utf-8').write(t2)
PY
verify $P/p05_tampered.txt

echo "=== p06 flip the signature marking line (P5 boundary probe) predicted: the marking is OUT-OF-PIN by contract — observe honestly ==="
python3 - <<'PY'
t=open('pocs/p01_pkg.txt',encoding='utf-8').read()
t2=t.replace("signature: unsigned","signature: forged",1)
assert t2!=t
open('pocs/p06_marking.txt','w',encoding='utf-8').write(t2)
PY
verify $P/p06_marking.txt

echo "=== p07 cut repro section (P5) predicted: exit 1 refusal ==="
grep -v -E "^---BEGIN REPRO COMMANDS---$|^---END REPRO COMMANDS---$|^python3 |^cargo test " $P/p01_pkg.txt > $P/p07_cut.txt
verify $P/p07_cut.txt

echo "=== p08 duplicate section (P5) predicted: exit 1 DUPLICATED ==="
python3 - <<'PY'
t=open('pocs/p01_pkg.txt',encoding='utf-8').read()
t2=t.replace("---BEGIN REPRO COMMANDS---\n","---BEGIN REPRO COMMANDS---\n---BEGIN REPRO COMMANDS---\n",1)
assert t2!=t
open('pocs/p08_dup.txt','w',encoding='utf-8').write(t2)
PY
verify $P/p08_dup.txt

echo "=== p09 broken anchor form (P5) predicted: exit 1 anchor form ==="
python3 - <<'PY'
t=open('pocs/p01_pkg.txt',encoding='utf-8').read()
t2=t.replace("commit_sha: ","commit_sha: zz",1)
assert t2!=t
open('pocs/p09_anchor.txt','w',encoding='utf-8').write(t2)
PY
verify $P/p09_anchor.txt

echo "=== p10 missing commit_sha line (P5) predicted: exit 1 missing ==="
grep -v "^commit_sha: " $P/p01_pkg.txt > $P/p10_nosha.txt
verify $P/p10_nosha.txt

echo "=== p11 emptied facts section (P5) predicted: exit 1 EMPTY ==="
python3 - <<'PY'
t=open('pocs/p01_pkg.txt',encoding='utf-8').read()
b=t.find("---BEGIN MACHINE FACTS (VERBATIM QUOTES)---")+len("---BEGIN MACHINE FACTS (VERBATIM QUOTES)---")+1
e=t.find("---END MACHINE FACTS---",b)
open('pocs/p11_empty.txt','w',encoding='utf-8').write(t[:b]+"\n"+t[e:])
PY
verify $P/p11_empty.txt

echo "=== p12 unknown flag (P8) predicted: usage exit 2 ==="
build pocs/p12_pkg.txt --bogus-flag

echo "=== p13 malformed key (P7) predicted: exit 1 not hex, no package written ==="
build pocs/p13_pkg.txt 
env METALOGOS_ATTEST_KEY=zz $MLOG audit evidence build --out $P/p13_pkg.txt ; echo "EXIT:$?"
ls $P/p13_pkg.txt 2>&1

echo "=== p14 keyed build: companion bundle (P7) predicted: bundle beside, subject = the package pin; the pin line itself is marking-free ==="
build pocs/p14_pkg.txt
env METALOGOS_ATTEST_KEY=6e1170000000000000000000000000000000000000000000000000000000aa17 $MLOG audit evidence build --out $P/p14_pkg.txt ; echo "EXIT:$?"
cd $TREE && env METALOGOS_ATTEST_KEY=6e1170000000000000000000000000000000000000000000000000000000aa17 $MLOG audit evidence build --out /tmp/rt1170/work/pocs/p14_pkg.txt ; echo "EXIT:$?"
cd /tmp/rt1170/work
ls $P/p14_pkg.txt.audit-evidence-bundle.json 2>&1
grep "package_digest: " $P/p14_pkg.txt | head -1
grep -o "\"package_digest\": \"[0-9a-f]*\"" $P/p14_pkg.txt.audit-evidence-bundle.json | head -1
echo "--- pin equality unsigned vs keyed (P1: the marking is out of the pin) ---"
D1=$(grep "package_digest: " $P/p02a.txt); D2=$(grep "package_digest: " $P/p14_pkg.txt)
[ "$D1" = "$D2" ] && echo "PIN-EQUAL: true — the marking does not move the pin" || echo "PIN-EQUAL: false — [$D1] vs [$D2]"

echo "=== p15 build outside a git tree (P5) predicted: exit 1 does not resolve ==="
mkdir -p /tmp/rt1170/nogit && cd /tmp/rt1170/nogit
$MLOG audit evidence build --out pkg.txt ; echo "EXIT:$?"
cd /tmp/rt1170/work

echo "=== p16 index entry cut (P5) predicted: exit 1 pin diverges ==="
python3 - <<'PY'
t=open('pocs/p01_pkg.txt',encoding='utf-8').read()
t2=t.replace("docs/audits/external-rfp.md\n","",1)
assert t2!=t
open('pocs/p16_idxcut.txt','w',encoding='utf-8').write(t2)
PY
verify $P/p16_idxcut.txt

echo "=== p17 truncated package (P5) predicted: exit 1 structure refusal ==="
head -c 400 $P/p01_pkg.txt > $P/p17_trunc.txt
verify $P/p17_trunc.txt

echo "=== p18 verify a missing file (P8) predicted: exit 1 loud ==="
verify $P/does-not-exist.txt

echo "=== p19 verify --json (P8) predicted: machine verdict {ok:true,...} ==="
verify $P/p01_pkg.txt --json

echo "=== p20 build --json (P8) predicted: machine verdict with the digest ==="
build pocs/p20_pkg.txt --json
