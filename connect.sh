#!/bin/bash
# Connect (or reconnect) the printer and the Bambu account. Safe to run again any time.
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
cd "$(dirname "$0")" && exec docker compose exec printshop python -B /app/server.py connect
