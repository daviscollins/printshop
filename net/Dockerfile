# Holds the network and firewall that printshop uses. It can't change the rules.
FROM alpine:3
RUN apk add --no-cache iptables
COPY rules.sh /rules.sh
CMD ["sh", "/rules.sh"]
