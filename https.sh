#!/bin/bash
# Makes the certificate for https://printshop.local, and renews it when it's about to run out. setup.sh runs it when
# LOCAL_HTTPS is on, and bonjour.sh once a day. Safe to run again.
#
# Phones and laptops have to trust ca.crt once. It can only vouch for printshop.local, not for any other website.
# The keys stay in https/, which the container can't see. If ca.key is lost, every device has to trust a new one.
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
cd "$(dirname "$0")"
NAME=printshop.local
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"
SSL=/usr/bin/openssl; [ -x "$SSL" ] || SSL=openssl
umask 077
mkdir -p https data

if [ ! -s https/ca.key ] || [ ! -s https/ca.crt ]; then
  cat > https/ca.cnf <<CNF
[req]
distinguished_name = name
prompt = no
x509_extensions = ca
[name]
CN = printshop at home ($NAME only)
[ca]
basicConstraints = critical, CA:TRUE, pathlen:0
keyUsage = critical, keyCertSign, cRLSign
extendedKeyUsage = serverAuth
subjectKeyIdentifier = hash
nameConstraints = critical, @limits
[limits]
permitted;DNS.1 = $NAME
excluded;IP.1 = 0.0.0.0/0.0.0.0
excluded;IP.2 = 0:0:0:0:0:0:0:0/0:0:0:0:0:0:0:0
CNF
  "$SSL" ecparam -name prime256v1 -genkey -noout -out https/ca.key
  "$SSL" req -x509 -new -key https/ca.key -sha256 -days 3650 -config https/ca.cnf -out https/ca.crt
  rm -f https/ca.cnf https/site.crt
fi

# Apple's devices refuse certificates that last longer than 825 days. Renew with 60 days left.
if ! "$SSL" x509 -in https/site.crt -noout -checkend $((60 * 86400)) >/dev/null 2>&1; then
  printf '%s\n' "basicConstraints = critical, CA:FALSE" "keyUsage = critical, digitalSignature" \
    "extendedKeyUsage = serverAuth" "subjectAltName = DNS:$NAME" "authorityKeyIdentifier = keyid" > https/site.ext
  "$SSL" ecparam -name prime256v1 -genkey -noout -out https/site.key.new
  "$SSL" req -new -key https/site.key.new -subj "/CN=$NAME" -out https/site.csr
  "$SSL" x509 -req -in https/site.csr -CA https/ca.crt -CAkey https/ca.key -set_serial "0x$("$SSL" rand -hex 15)" \
    -days 800 -sha256 -extfile https/site.ext -out https/site.crt.new 2>/dev/null
  "$SSL" verify -CAfile https/ca.crt https/site.crt.new >/dev/null
  mv https/site.key.new https/site.key; mv https/site.crt.new https/site.crt
  rm -f https/site.csr https/site.ext
  # Caddy only reads the files again when it's told to
  if grep -qsF "https://$NAME" "$CADDYFILE"; then
    caddy reload --force --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1 || echo "   Caddy didn't reload, so it still has the old certificate"
  fi
fi
cp https/ca.crt data/printshop-local.crt   # what devices download; there's nothing secret in it
