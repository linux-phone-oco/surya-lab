#!/bin/sh
# Takes out the pages `tad render` once wrote into a base's docs/ (headed "Generated from data/ by tad"): tad has no
# render since 2026-12-11, so they stand still while the data moves, and a page that says generated and is not serves
# nobody. A page nothing else in the repository names is removed; one that a README, the overview or a brief names is
# kept and said, to be made a composed page (`ikb composed-page`, queries/page-next, page-decisions, page-stands) with
# the link moved in the same change. Run in the base's folder; prints one line per page. Ends 0.
#   drop-rendered.sh [--dry-run]
set -eu
dry=0; [ "${1:-}" = --dry-run ] && dry=1
top=$(git rev-parse --show-toplevel)
# a docs/ that is served as a site (docs/_config.yml) has addresses people link to, from other repositories too: left as it is
if [ -f docs/_config.yml ]; then echo "docs/ is served as a site (docs/_config.yml): nothing removed; its pages become composed pages at the same addresses"; exit 0; fi
for f in docs/*.md; do
	[ -f "$f" ] || continue
	head -5 "$f" | grep -q 'Generated from data/ by tad' || continue
	rel=$(git ls-files --full-name -- "$f")
	name=$(basename "$f")
	# named by any tracked file that is not itself a rendered page
	named=$(git -C "$top" grep -l -e "docs/$name" -e "]($name)" -e "($name#" -- . ':!*/docs/*.md' ':!docs/*.md' 2>/dev/null | head -3 | tr '\n' ' ' || true)
	if [ -n "$named" ]; then echo "$f: kept - named by $named; make it a composed page"; continue; fi
	if [ "$dry" = 1 ]; then echo "$f: would be removed"; else git rm -q -- "$f" && echo "$f: removed"; fi
done
