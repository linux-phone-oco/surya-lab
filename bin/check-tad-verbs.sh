#!/bin/sh
# A base's tracked scripts, Makefile and workflows call only verbs the pinned tad has: a tool that drops a verb (tad
# render, 2026-12-11) must not leave a caller that fails quietly or checks nothing. Reads `tad --help` of the tad on the
# PATH (the one the base pins) and every `tad VERB` / `$(TAD) VERB` that starts a command in Makefile*, *.mk, bin/*.sh and
# .github/workflows/*.yml; names each unknown verb with its place and ends 1; 0 when all are known.
#   check-tad-verbs.sh [DIR]      (default: the repository's root)
set -eu
cd "${1:-$(git rev-parse --show-toplevel)}"
known=$(tad --help 2>&1 | sed -n 's/^  \([a-z][a-z-]*\)  .*/\1/p' | tr '\n' ' ')
[ -n "$known" ] || { echo "check-tad-verbs: tad --help names no verb" >&2; exit 2; }
known="$known q r"
bad=0
for f in $(git ls-files -- 'Makefile*' '*.mk' 'bin/*.sh' '.github/workflows/*.yml' 2>/dev/null); do
	[ -f "$f" ] || continue
	out=$(perl -ne '
		next if /^\s*#/;
		while (/(?:^[\s@-]*(?:-\s*)?(?:run:\s*)?|[;&|(`]\s*|\$\(\s*)tad\s+([a-z][a-z-]*)(?=\s|;|$|\)|&|\|)/g) { print "$.:$1\n" }
		while (/(?:\$\(TAD\)|\$\{TAD\}|\$TAD)\s+([a-z][a-z-]*)(?=\s|;|$|\)|&|\|)/g) { print "$.:$1\n" }
	' "$f")
	for hit in $out; do
		line=${hit%%:*}; verb=${hit#*:}
		case " $known " in *" $verb "*) ;; *) echo "$f:$line: tad $verb - the pinned tad ($(tad --version | head -1)) has no such verb"; bad=1 ;; esac
	done
done
exit $bad
