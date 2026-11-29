#!/bin/sh
# Checks that tie the repository together (Rust crates, Python package, copied files).
# Run from the repository root: sh ci/check.sh
set -eu

fail() { echo "check failed: $1" >&2; exit 1; }

# One version number for the crates and the Python package.
crates=$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version = "\(.*\)"/\1/p;}' Cargo.toml)
python=$(sed -n 's/^version = "\(.*\)"/\1/p' python/pyesma/pyproject.toml)
module=$(sed -n 's/^__version__ = "\(.*\)"/\1/p' python/pyesma/src/pyesma/__init__.py)
[ -n "$crates" ] || fail "no version in Cargo.toml"
[ "$crates" = "$python" ] || fail "Cargo.toml has $crates, pyproject.toml has $python"
[ "$crates" = "$module" ] || fail "Cargo.toml has $crates, pyesma.__version__ is $module"

# The licences copied into each crate and into the Python package match the root ones.
for name in LICENSE-MIT LICENSE-APACHE; do
  for copy in crates/*/"$name" python/pyesma/"$name"; do
    cmp -s "$name" "$copy" || fail "$copy differs from $name"
  done
done

# pyesma accepts every real ISIN used by the Rust tests.
# Needs the package installed first: pip install ./python/pyesma
python3 -I -c "import pyesma" 2>/dev/null || fail "pyesma is not installed: run 'pip install ./python/pyesma' first"
python3 -I - crates/esma-core/tests/data/isins.txt <<'PY'
import sys
import pyesma
isins = open(sys.argv[1]).read().split()
assert len(isins) == 1288, len(isins)
bad = [i for i in isins if not pyesma.isin_is_valid(i)]
assert not bad, bad[:5]
PY

echo "ok: version $crates"
