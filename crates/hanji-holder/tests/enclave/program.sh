#!/bin/sh
echo "$$" > "$0.process"
cat > "$0.request"
sleep "$(cat "$0.seconds")"
cat "$0.words" >&2
cat "$0.answer"
status="$(cat "$0.status")"
if [ "$status" = killed ]; then
  kill -KILL "$$"
fi
exit "$status"
