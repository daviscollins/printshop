#!/bin/sh
# The firewall of printshop-rust.local. The server and the made-up printers can reach each other and answer visitors.
# Nothing in here can start a connection to the internet, this computer, or anything at home.
set -eu
for tables in iptables ip6tables; do
  "$tables" -F OUTPUT
  [ "$tables" = ip6tables ] || "$tables" -A OUTPUT -d 127.0.0.11 -j REJECT # Docker's own, which asks the internet for names
  "$tables" -A OUTPUT -o lo -j ACCEPT
  "$tables" -A OUTPUT -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
  "$tables" -A OUTPUT -j REJECT
done
touch /tmp/ready
trap 'exit 0' TERM INT
while :; do sleep 3600 & wait $!; done
