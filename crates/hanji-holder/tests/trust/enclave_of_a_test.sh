#!/bin/sh
if [ -f "$0.status" ]; then
  cat > /dev/null
  exit "$(cat "$0.status")"
fi
exec /usr/bin/nc -U "$0.socket"
