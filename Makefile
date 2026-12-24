# Thin entry point: this device's base is kept by tad; the standing tables follow grenudi/ideal-knowledge-base.
SHELL := /bin/bash
TAD ?= tad

.PHONY: setup check canon verify land-regen
setup:            ## install tad and ikb from their pinned releases (checksums checked)
	./bin/install-tad.sh
	$(TAD) engine
	sh bin/install-ikb.sh
check:            ## every row and every rule across tables (tables.toml)
	$(TAD) check
canon:            ## rewrite the data in canonical form
	$(TAD) canon
land-regen: canon  ## what land runs after rebasing a branch onto a moved main (lab-machine bin/land, PR 79)
	ikb compose
verify: check     ## what CI runs: data is valid and canonical
	cargo test -q --locked --manifest-path procedures/steps/Cargo.toml --test how_it_stands
	ikb compose --check
	@before="$$(find data -type f -print0 2>/dev/null | sort -z | xargs -0 sha256sum 2>/dev/null)"; \
	$(TAD) canon; \
	after="$$(find data -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	if [ "$$before" != "$$after" ]; then \
	  echo "data/ was not canonical and has been rewritten. Review and commit:"; \
	  diff <(echo "$$before") <(echo "$$after") || true; exit 1; \
	fi; echo "verify: data canonical"

# Tracked text holds only stand-ins for hardware addresses, private network addresses and IMEI numbers: lab-tools'
# text-tidy at its pinned release. `make mask` puts them in, with this lab machine's own map.
TIDY_TAG := text-tidy-v0.1.0
TIDY := $(HOME)/.cache/text-tidy/$(TIDY_TAG)
TIDY_MAP ?= $(HOME)/.config/devlab/xiaomi-surya/stand-ins.txt
.PHONY: tidy mask
$(TIDY)/bin/text-tidy:
	cargo install --locked -q --git https://github.com/linux-phone-oco/lab-tools --tag $(TIDY_TAG) --root $(TIDY) text-tidy
tidy: $(TIDY)/bin/text-tidy
	$< check --map $(TIDY_MAP)
# Only what differs from origin/main (changed, or new) is masked: a file the branch does not touch keeps what it holds,
# a name in a tool among it. New files are put in git's index first, so that they are seen.
# A map that the older tool wrote empty is refused, by --new-map too: delete it first.
mask: $(TIDY)/bin/text-tidy
	@set -e; git add -N .; base=$$(git merge-base origin/main HEAD); own=$$(git -c core.quotePath=false diff --name-only $$base); \
	rc=0; $< mask --map $(TIDY_MAP) || rc=$$?; \
	git -c core.quotePath=false diff --name-only $$base | grep -vxF -e "$$own" | xargs -r -d '\n' git checkout -q $$base --; \
	test $$rc -le 1; $< check --map $(TIDY_MAP); \
	echo "make mask: only files that differ from origin/main are changed - read the diff (git diff) before you commit"
verify: tidy

# `gather --land` files a report's rows as the phone wrote them (the report itself stays on the lab machine).
# In the watch's own clone a pre-commit hook puts the stand-ins
# in before anything is committed or pushed, and a commit that cannot be masked is not made. Until lab-tools' gather
# masks for itself; installed once on the lab machine, again if that clone is made anew.
GATHER_CLONE ?= $(HOME)/.local/state/devlab/xiaomi-surya/places/surya-lab
.PHONY: gather-mask-hook
gather-mask-hook:
	printf '#!/bin/sh\nmake -s mask && git add -A\n' >$(GATHER_CLONE)/.git/hooks/pre-commit
	chmod 755 $(GATHER_CLONE)/.git/hooks/pre-commit
