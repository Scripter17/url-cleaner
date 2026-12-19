#!/usr/bin/bash

set -euo pipefail

mkdir -p better-url-bench/out

tabs 12;

cargo run --bin urlc-tool -- build burl-bench --no-default-features

echo '## Without PSL'

# echo; cat better-url-bench/data/idna-ascii.txt     | target/release/better-url-bench idna ascii   --all | tee bett-yes-psler-url-bench/out/A2A-no-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title A2A                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna-unicode.txt   | target/release/better-url-bench idna ascii   --all | tee bett-yes-psler-url-bench/out/U2A-no-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title U2A                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna.txt           | target/release/better-url-bench idna ascii   --all | tee bett-yes-psler-url-bench/out/D2A-no-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title D2A                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna-ascii.txt     | target/release/better-url-bench idna unicode --all | tee bett-yes-psler-url-bench/out/A2U-no-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title A2U                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna-unicode.txt   | target/release/better-url-bench idna unicode --all | tee bett-yes-psler-url-bench/out/U2U-no-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title U2U                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna.txt           | target/release/better-url-bench idna unicode --all | tee bett-yes-psler-url-bench/out/D2U-no-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title D2U                --columns BURL Servo Ada
# echo; cat better-url-bench/data/hosts.txt          | target/release/better-url-bench parse host         | tee bett-yes-psler-url-bench/out/hosts-no-psl.txt          | faketty cut -f 2-12          | target/release/better-url-bench monitor --markdown --title Hosts  --no-factor --columns File SpecialNotFile NonSpecial Domain Ipv4 Ipv6 Opaque Empty ServoNormal ServoOpaque
echo; cat better-url-bench/data/top100.txt         | target/release/better-url-bench parse url --all    | tee better-url-bench/out/top100-no-psl.txt         | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title top100             --columns BURL 'Ref BURL' Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/wikipedia_100k.txt | target/release/better-url-bench parse url --all    | tee better-url-bench/out/wikipedia_100k-no-psl.txt | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title wikipedia_100k     --columns BURL 'Ref BURL' Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/reddit.txt         | target/release/better-url-bench parse url --all    | tee better-url-bench/out/reddit-no-psl.txt         | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title reddit             --columns BURL 'Ref BURL' Servo Servo+ Ada Ada+

cargo run --bin urlc-tool -- build burl-bench --no-default-features --features psl

echo '## With PSL'

# echo; cat better-url-bench/data/idna-ascii.txt     | target/release/better-url-bench idna ascii   --all | tee be-yes-psltter-url-bench/out/A2A-yes-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title A2A                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna-unicode.txt   | target/release/better-url-bench idna ascii   --all | tee be-yes-psltter-url-bench/out/U2A-yes-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title U2A                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna.txt           | target/release/better-url-bench idna ascii   --all | tee be-yes-psltter-url-bench/out/D2A-yes-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title D2A                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna-ascii.txt     | target/release/better-url-bench idna unicode --all | tee be-yes-psltter-url-bench/out/A2U-yes-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title A2U                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna-unicode.txt   | target/release/better-url-bench idna unicode --all | tee be-yes-psltter-url-bench/out/U2U-yes-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title U2U                --columns BURL Servo Ada
# echo; cat better-url-bench/data/idna.txt           | target/release/better-url-bench idna unicode --all | tee be-yes-psltter-url-bench/out/D2U-yes-psl.txt            | faketty cut -f 2,3,6         | target/release/better-url-bench monitor --markdown --title D2U                --columns BURL Servo Ada
# echo; cat better-url-bench/data/hosts.txt          | target/release/better-url-bench parse host         | tee be-yes-psltter-url-bench/out/hosts-yes-psl.txt          | faketty cut -f 2-12          | target/release/better-url-bench monitor --markdown --title Hosts  --no-factor --columns File SpecialNotFile NonSpecial Domain Ipv4 Ipv6 Opaque Empty ServoNormal ServoOpaque
echo; cat better-url-bench/data/top100.txt         | target/release/better-url-bench parse url --all    | tee better-url-bench/out/top100-yes-psl.txt         | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title top100             --columns BURL 'Ref BURL' Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/wikipedia_100k.txt | target/release/better-url-bench parse url --all    | tee better-url-bench/out/wikipedia_100k-yes-psl.txt | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title wikipedia_100k     --columns BURL 'Ref BURL' Servo Servo+ Ada Ada+
echo; cat better-url-bench/data/reddit.txt         | target/release/better-url-bench parse url --all    | tee better-url-bench/out/reddit-yes-psl.txt         | faketty cut -f 2,3,6,9,12,15 | target/release/better-url-bench monitor --markdown --title reddit             --columns BURL 'Ref BURL' Servo Servo+ Ada Ada+
