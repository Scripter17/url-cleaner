#!/usr/bin/bash

set -euo pipefail



fail=0

if ! which -s faketty; then echo "faketty not found; Install it with cargo install faketty"; fail=1; fi
if ! which -s jq     ; then echo "jq not found"                                            ; fail=1; fi

if [ $fail -eq 1 ]; then
  exit 1
fi



echo "Compiling Better URL Bench without PSL"

if [ -e target/release/better-url-bench-without-psl ]; then
  cp target/release/better-url-bench-without-psl target/release-better-url-bench
fi

RUSTFLAGS=-Awarnings cargo build -r --config profile.release.strip=false --config profile.release.debug=2 -p better-url-bench

cp target/release/better-url-bench target/release/better-url-bench-without-psl



echo
echo "Compiling Better URL Bench with PSL"

if [ -e target/release/better-url-bench-with-psl ]; then
  cp target/release/better-url-bench-with-psl target/release-better-url-bench
fi

RUSTFLAGS=-Awarnings cargo build -r --config profile.release.strip=false --config profile.release.debug=2 -p better-url-bench --features psl

cp target/release/better-url-bench target/release/better-url-bench-with-psl



echo

echo -n 'top100          : '; cat better-url-bench/data/top100.txt                                | wc -l
echo -n 'wikipedia_100k  : '; cat better-url-bench/data/wikipedia_100k.txt                        | wc -l
echo -n 'reddit          : '; cat better-url-bench/data/reddit.txt                                | wc -l
echo -n 'join-urltestdata: '; cat better-url-bench/data/join-urltestdata.json                     | jq '(.bases | length) * (.joins | length)'
echo -n 'IDNA            : '; cat better-url-bench/data/idna.txt                                  | wc -l
echo -n 'IDNA ASCII      : '; cat better-url-bench/data/idna.txt | grep -Pv '[\x{80}-\x{10ffff}]' | wc -l
echo -n 'IDNA Unicode    : '; cat better-url-bench/data/idna.txt | grep -P  '[\x{80}-\x{10ffff}]' | wc -l



mkdir -p better-url-bench/out



echo
echo '## Without PSL'

echo; cat better-url-bench/data/top100.txt            | target/release/better-url-bench-without-psl parse url  --all       | tee better-url-bench/out/parse-top100-without-psl.txt        | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title parse-top100-without-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/wikipedia_100k.txt    | target/release/better-url-bench-without-psl parse url  --all       | tee better-url-bench/out/parse-wikipedia_100k-without-psl    | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title parse-wikipedia_100k-without-psl --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/reddit.txt            | target/release/better-url-bench-without-psl parse url  --all       | tee better-url-bench/out/parse-reddit-without-psl.txt        | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title parse-reddit-without-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/join-urltestdata.json | target/release/better-url-bench-without-psl parse join --all       | tee better-url-bench/out/join-urltestdata-without-psl.txt    | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title join-urltestdata-without-psl     --columns BURL Servo Ada

echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-without-psl get url scheme   --all --num 5000 | tee better-url-bench/out/get-scheme-top100-without-psl.txt   | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-scheme-top100-without-psl   --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-without-psl get url username --all --num 5000 | tee better-url-bench/out/get-username-top100-without-psl.txt | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-username-top100-without-psl --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-without-psl get url password --all --num 5000 | tee better-url-bench/out/get-password-top100-without-psl.txt | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-password-top100-without-psl --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-without-psl get url host     --all --num 5000 | tee better-url-bench/out/get-host-top100-without-psl.txt     | faketty cut -f 2,3,6,9,12    | target/release/better-url-bench monitor --markdown --title get-host-top100-without-psl     --columns 'BURL string' 'BURL typed' 'Servo string' 'Servo typed' Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-without-psl get url path     --all --num 5000 | tee better-url-bench/out/get-path-top100-without-psl.txt     | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-path-top100-without-psl     --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-without-psl get url query    --all --num 5000 | tee better-url-bench/out/get-query-top100-without-psl.txt    | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-query-top100-without-psl    --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-without-psl get url fragment --all --num 5000 | tee better-url-bench/out/get-fragment-top100-without-psl.txt | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-fragment-top100-without-psl --columns 'BURL string' 'BURL typed' Servo Ada



echo
echo '## With PSL'

echo; cat better-url-bench/data/top100.txt            | target/release/better-url-bench-with-psl parse url  --all       | tee better-url-bench/out/parse-top100-with-psl.txt         | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title parse-top100-with-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/wikipedia_100k.txt    | target/release/better-url-bench-with-psl parse url  --all       | tee better-url-bench/out/parse-wikipedia_100k-with-psl.txt | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title parse-wikipedia_100k-with-psl --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/reddit.txt            | target/release/better-url-bench-with-psl parse url  --all       | tee better-url-bench/out/parse-reddit-with-psl.txt         | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title parse-reddit-with-psl         --columns BURL RBURL Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/join-urltestdata.json | target/release/better-url-bench-with-psl parse join --all       | tee better-url-bench/out/join-urltestdata-with-psl.txt     | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title join-urltestdata-with-psl     --columns BURL Servo Ada

echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-with-psl get url scheme   --all --num 5000 | tee better-url-bench/out/get-scheme-top100-with-psl.txt    | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-scheme-top100-with-psl   --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-with-psl get url username --all --num 5000 | tee better-url-bench/out/get-username-top100-with-psl.txt  | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-username-top100-with-psl --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-with-psl get url password --all --num 5000 | tee better-url-bench/out/get-password-top100-with-psl.txt  | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-password-top100-with-psl --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-with-psl get url host     --all --num 5000 | tee better-url-bench/out/get-host-top100-with-psl.txt      | faketty cut -f 2,3,6,9,12    | target/release/better-url-bench monitor --markdown --title get-host-top100-with-psl     --columns 'BURL string' 'BURL typed' 'Servo string' 'Servo typed' Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-with-psl get url path     --all --num 5000 | tee better-url-bench/out/get-path-top100-with-psl.txt      | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-path-top100-with-psl     --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-with-psl get url query    --all --num 5000 | tee better-url-bench/out/get-query-top100-with-psl.txt     | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-query-top100-with-psl    --columns 'BURL string' 'BURL typed' Servo Ada
echo; cat better-url-bench/data/top100.txt | target/release/better-url-bench-with-psl get url fragment --all --num 5000 | tee better-url-bench/out/get-fragment-top100-with-psl.txt  | faketty cut -f 2,3,6,9       | target/release/better-url-bench monitor --markdown --title get-fragment-top100-with-psl --columns 'BURL string' 'BURL typed' Servo Ada



echo
echo "## IDNA"

echo; cat better-url-bench/data/idna.txt                                  | target/release/better-url-bench idna ascii   --all | tee better-url-bench/out/domain-to-ascii.txt    | faketty cut -f 2,3,6 | target/release/better-url-bench monitor --markdown --title domain-to-ascii    --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -Pv '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna ascii   --all | tee better-url-bench/out/ascii-to-ascii.txt     | faketty cut -f 2,3,6 | target/release/better-url-bench monitor --markdown --title ascii-to-ascii     --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -P  '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna ascii   --all | tee better-url-bench/out/unicode-to-ascii.txt   | faketty cut -f 2,3,6 | target/release/better-url-bench monitor --markdown --title unicode-to-ascii   --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt                                  | target/release/better-url-bench idna unicode --all | tee better-url-bench/out/domain-to-unicode.txt  | faketty cut -f 2,3,6 | target/release/better-url-bench monitor --markdown --title domain-to-unicode  --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -Pv '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna unicode --all | tee better-url-bench/out/ascii-to-unicode.txt   | faketty cut -f 2,3,6 | target/release/better-url-bench monitor --markdown --title ascii-to-unicode   --columns BURL Servo Ada
echo; cat better-url-bench/data/idna.txt | grep -P  '[\x{80}-\x{10ffff}]' | target/release/better-url-bench idna unicode --all | tee better-url-bench/out/unicode-to-unicode.txt | faketty cut -f 2,3,6 | target/release/better-url-bench monitor --markdown --title unicode-to-unicode --columns BURL Servo Ada
