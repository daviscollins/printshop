#!/bin/sh
# printshop may answer visitors, reach the internet (Bambu's cloud) and talk to the printer: port 8883 at a home address.
# It may not start any other connection to this computer, other containers or anything at home. If a rule fails this
# exits, and printshop doesn't start.
set -eu
iptables -F OUTPUT
iptables -A OUTPUT -o lo -j ACCEPT
iptables -A OUTPUT -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
# Any home address, because the router can give the printer a new one
for net in 10.0.0.0/8 172.16.0.0/12 192.168.0.0/16; do
  iptables -A OUTPUT -d "$net" -p tcp --dport 8883 -j ACCEPT
done
for net in 0.0.0.0/8 10.0.0.0/8 100.64.0.0/10 169.254.0.0/16 172.16.0.0/12 192.168.0.0/16 224.0.0.0/4; do
  iptables -A OUTPUT -d "$net" -j REJECT
done
# IPv6: only replies
ip6tables -F OUTPUT
ip6tables -A OUTPUT -o lo -j ACCEPT
ip6tables -A OUTPUT -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
ip6tables -A OUTPUT -j REJECT
touch /tmp/ready
echo "firewall ready"
trap 'exit 0' TERM INT
while :; do sleep 3600 & wait $!; done
