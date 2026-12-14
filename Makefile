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
verify: check     ## what CI runs: data is valid and canonical
	@before="$$(find data -type f -print0 2>/dev/null | sort -z | xargs -0 sha256sum 2>/dev/null)"; \
	$(TAD) canon; \
	after="$$(find data -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	if [ "$$before" != "$$after" ]; then \
	  echo "data/ was not canonical and has been rewritten. Review and commit:"; \
	  diff <(echo "$$before") <(echo "$$after") || true; exit 1; \
	fi; echo "verify: data canonical"
