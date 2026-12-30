#!/bin/sh
# The firewall of the Python server on a copy. It can answer visitors and connect to the owner's printers, and nothing else:
# not to the internet, the Bambu account, the owner's printshop, this computer, or anything else at home.
set -eu
for tables in iptables ip6tables; do
  "$tables" -F OUTPUT
  [ "$tables" = ip6tables ] || "$tables" -A OUTPUT -d 127.0.0.11 -j REJECT # Docker's own, which asks the internet for names
  "$tables" -A OUTPUT -o lo -j ACCEPT
  "$tables" -A OUTPUT -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
  [ "$tables" = ip6tables ] || for printer in $PRINTERS; do "$tables" -A OUTPUT -d "$printer" -p tcp --dport 8883 -j ACCEPT; done
  "$tables" -A OUTPUT -j REJECT
done
touch /tmp/ready
trap 'exit 0' TERM INT
while :; do sleep 3600 & wait $!; done
