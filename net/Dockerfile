# Holds the network and firewall that printshop uses. It can't change the rules.
# Pinned, so that a build matches the published image and downloads it. Move it on for each release.
FROM alpine:3@sha256:deacde40308b959536d03736c06b3d40e090189155a25fe244ec5c606cf9dc2e
RUN apk add --no-cache iptables
COPY rules.sh /rules.sh
CMD ["sh", "/rules.sh"]
