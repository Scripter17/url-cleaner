#!/usr/bin/bash

set -euo pipefail



if ps -ef | grep -P '\d (kcompactd0|fstrim)$'; then
  echo "Kcompactd0/fstrim running; Come back later."

  exit 1
fi



echo "Compiling Better URL Bench without PSL"

RUSTFLAGS=-Awarnings cargo build -r --config profile.release.strip=false --config profile.release.debug=2 -p better-url-bench

cp target/release/better-url-bench target/release/better-url-bench-without-psl

echo



echo "Compiling Better URL Bench with PSL"

RUSTFLAGS=-Awarnings cargo build -r --config profile.release.strip=false --config profile.release.debug=2 -p better-url-bench --features psl

cp target/release/better-url-bench target/release/better-url-bench-with-psl

echo



mkdir -p better-url-bench/out



echo '## Parse/Join Without PSL'

echo; cat better-url-bench/data/top100.txt         | target/release/better-url-bench-without-psl parse url --all      | tee better-url-bench/out/parse-top100-without-psl.txt         | target/release/better-url-bench monitor --markdown --title parse-top100-without-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/wikipedia_100k.txt | target/release/better-url-bench-without-psl parse url --all      | tee better-url-bench/out/parse-wikipedia_100k-without-psl.txt | target/release/better-url-bench monitor --markdown --title parse-wikipedia_100k-without-psl --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/reddit.txt         | target/release/better-url-bench-without-psl parse url --all      | tee better-url-bench/out/parse-reddit-without-psl.txt         | target/release/better-url-bench monitor --markdown --title parse-reddit-without-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; target/release/better-url-bench-without-psl parse join --all --data better-url-bench/data/join-urltestdata.json | tee better-url-bench/out/join-urltestdata-without-psl.txt     | target/release/better-url-bench monitor --markdown --title join-urltestdata-without-psl     --columns BURL       Servo        Ada

echo



echo '## Parse/Join With PSL'

echo; cat better-url-bench/data/top100.txt         | target/release/better-url-bench-with-psl parse url --all      | tee better-url-bench/out/parse-top100-with-psl.txt         | target/release/better-url-bench monitor --markdown --title parse-top100-with-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/wikipedia_100k.txt | target/release/better-url-bench-with-psl parse url --all      | tee better-url-bench/out/parse-wikipedia_100k-with-psl.txt | target/release/better-url-bench monitor --markdown --title parse-wikipedia_100k-with-psl --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/reddit.txt         | target/release/better-url-bench-with-psl parse url --all      | tee better-url-bench/out/parse-reddit-with-psl.txt         | target/release/better-url-bench monitor --markdown --title parse-reddit-with-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; target/release/better-url-bench-with-psl parse join --all --data better-url-bench/data/join-urltestdata.json | tee better-url-bench/out/join-urltestdata-with-psl.txt     | target/release/better-url-bench monitor --markdown --title join-urltestdata-with-psl     --columns BURL       Servo        Ada

echo



echo '## Get parts'

echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench get url scheme   --all --num 5000 | tee better-url-bench/out/get-scheme-top100.txt   | target/release/better-url-bench monitor --markdown --title get-scheme-top100   --columns 'BURL String' 'BURL Typed' 'Servo String'               'Ada String'
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench get url username --all --num 5000 | tee better-url-bench/out/get-username-top100.txt | target/release/better-url-bench monitor --markdown --title get-username-top100 --columns 'BURL String' 'BURL Typed' 'Servo String'               'Ada String'
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench get url password --all --num 5000 | tee better-url-bench/out/get-password-top100.txt | target/release/better-url-bench monitor --markdown --title get-password-top100 --columns 'BURL String' 'BURL Typed' 'Servo String'               'Ada String'
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench get url host     --all --num 5000 | tee better-url-bench/out/get-host-top100.txt     | target/release/better-url-bench monitor --markdown --title get-host-top100     --columns 'BURL String' 'BURL Typed' 'Servo String' 'Servo Typed' 'Ada String'
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench get url path     --all --num 5000 | tee better-url-bench/out/get-path-top100.txt     | target/release/better-url-bench monitor --markdown --title get-path-top100     --columns 'BURL String' 'BURL Typed' 'Servo String'               'Ada String'
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench get url query    --all --num 5000 | tee better-url-bench/out/get-query-top100.txt    | target/release/better-url-bench monitor --markdown --title get-query-top100    --columns 'BURL String' 'BURL Typed' 'Servo String'               'Ada String'
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench get url fragment --all --num 5000 | tee better-url-bench/out/get-fragment-top100.txt | target/release/better-url-bench monitor --markdown --title get-fragment-top100 --columns 'BURL String' 'BURL Typed' 'Servo String'               'Ada String'

echo



echo "## IDNA"

echo; cat better-url-bench/data/idna.txt                                  | target/release/better-url-bench idna ascii   --all | tee better-url-bench/out/domain-to-ascii.txt    | target/release/better-url-bench monitor --markdown --title domain-to-ascii    --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -Pv '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna ascii   --all | tee better-url-bench/out/ascii-to-ascii.txt     | target/release/better-url-bench monitor --markdown --title ascii-to-ascii     --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -P  '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna ascii   --all | tee better-url-bench/out/unicode-to-ascii.txt   | target/release/better-url-bench monitor --markdown --title unicode-to-ascii   --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt                                  | target/release/better-url-bench idna unicode --all | tee better-url-bench/out/domain-to-unicode.txt  | target/release/better-url-bench monitor --markdown --title domain-to-unicode  --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -Pv '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna unicode --all | tee better-url-bench/out/ascii-to-unicode.txt   | target/release/better-url-bench monitor --markdown --title ascii-to-unicode   --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -P  '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna unicode --all | tee better-url-bench/out/unicode-to-unicode.txt | target/release/better-url-bench monitor --markdown --title unicode-to-unicode --columns BURL Servo Ada

echo
