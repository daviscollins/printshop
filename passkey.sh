#!/bin/bash
# Makes a one-time link for adding a passkey.   passkey.sh reset   removes every passkey and signs everyone out.
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
cd "$(dirname "$0")" && exec docker compose exec printshop python -B /app/server.py passkey "$@"
