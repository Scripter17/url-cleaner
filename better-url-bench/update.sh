#!/usr/bin/bash

echo "Updating Better URL Bench's data"

cd "$(dirname "$0")"

echo "Updating PSL data"
curl 'https://publicsuffix.org/list/public_suffix_list.dat' -so src/public_suffix_list.dat

echo "Updating join-urltestdata.json"
cat ../better-url/src/tests/data/urltestdata.json | jq 'map(select(.base)? | [.base, .input]) | transpose | {bases: (.[0] | unique), joins: (.[1] | unique)}' > data/join-urltestdata.json
