#!/bin/bash
set -u
limit=${1:-3000}
remote=$(git remote get-url origin) || exit 2
newest() { git ls-remote "$remote" refs/heads/originals 2>/dev/null | cut -f1; }
known=$(git rev-parse --verify --quiet refs/remotes/origin/originals)
end=$((SECONDS + limit))
while [ $SECONDS -lt $end ]; do
  now=$(newest)
  if [ -n "$now" ] && [ "$now" != "$known" ]; then
    git fetch --quiet origin originals:refs/remotes/origin/originals
    echo "news on originals:"
    git log --format='%h %s' "${known:+$known..}$now" | head -20
    exit 0
  fi
  sleep 60
done
echo "no news on originals, go on with your score card"
