#!/bin/bash
# Makes the certificate for https://printshop.local, and renews it when it's about to run out. setup.sh runs it when
# LOCAL_HTTPS is on, and bonjour.sh once a day. Safe to run again. With a name, does the same for that one, with an
# authority of its own: dev-site.sh does it for printshop-dev.local.
#
# Phones and laptops have to trust ca.crt once. It can only vouch for printshop.local, not for any other website.
# The keys stay in https/, which the container can't see. If ca.key is lost, every device has to trust a new one.
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
cd "$(dirname "$0")"
NAME="${1:-printshop.local}"
# Where its files go, and where the authority's certificate is put for devices to download
if [ "$NAME" = printshop.local ]; then OWN=https; PUBLIC=data/printshop-local.crt
else OWN="https/${NAME%.local}"; PUBLIC="$OWN/public/ca.crt"; fi
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"
SSL=/usr/bin/openssl; [ -x "$SSL" ] || SSL=openssl
umask 077
mkdir -p "$OWN" "$(dirname "$PUBLIC")"

if [ ! -s "$OWN/ca.key" ] || [ ! -s "$OWN/ca.crt" ]; then
  cat > "$OWN/ca.cnf" <<CNF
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
  "$SSL" ecparam -name prime256v1 -genkey -noout -out "$OWN/ca.key"
  "$SSL" req -x509 -new -key "$OWN/ca.key" -sha256 -days 3650 -config "$OWN/ca.cnf" -out "$OWN/ca.crt"
  rm -f "$OWN/ca.cnf" "$OWN/site.crt"
fi

# Apple's devices refuse certificates that last longer than 825 days. Renew with 60 days left.
if ! "$SSL" x509 -in "$OWN/site.crt" -noout -checkend $((60 * 86400)) >/dev/null 2>&1; then
  printf '%s\n' "basicConstraints = critical, CA:FALSE" "keyUsage = critical, digitalSignature" \
    "extendedKeyUsage = serverAuth" "subjectAltName = DNS:$NAME" "authorityKeyIdentifier = keyid" > "$OWN/site.ext"
  "$SSL" ecparam -name prime256v1 -genkey -noout -out "$OWN/site.key.new"
  "$SSL" req -new -key "$OWN/site.key.new" -subj "/CN=$NAME" -out "$OWN/site.csr"
  "$SSL" x509 -req -in "$OWN/site.csr" -CA "$OWN/ca.crt" -CAkey "$OWN/ca.key" -set_serial "0x$("$SSL" rand -hex 15)" \
    -days 800 -sha256 -extfile "$OWN/site.ext" -out "$OWN/site.crt.new" 2>/dev/null
  "$SSL" verify -CAfile "$OWN/ca.crt" "$OWN/site.crt.new" >/dev/null
  mv "$OWN/site.key.new" "$OWN/site.key"; mv "$OWN/site.crt.new" "$OWN/site.crt"
  rm -f "$OWN/site.csr" "$OWN/site.ext"
  # Caddy only reads the files again when it's told to
  if grep -qsF "https://$NAME" "$CADDYFILE"; then
    caddy reload --force --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1 || echo "   Caddy didn't reload, so it still has the old certificate"
  fi
fi
cp "$OWN/ca.crt" "$PUBLIC"   # what devices download; there's nothing secret in it
