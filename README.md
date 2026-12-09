# Practical TLA+: Study Companion

Original notes for Hillel Wayne’s *Practical TLA+: Planning Driven Development* (Apress, 2018, first edition). The [publisher’s edition record](https://link.springer.com/book/10.1007/978-1-4842-3829-5) and its front-matter contents, printed pp. v–ix, establish the order of the 11 chapters and three appendices. Section identifiers and headings in this guide are editorial. Examples, explanations, and exercises here are original.

## Reader

Run `python3 -m http.server 8000 --bind 127.0.0.1` from the repository root and open <http://127.0.0.1:8000/>. The reader uses pinned CDN assets for Markdown and code display; it has no public Pages deployment.

## Pickup lab

Get the `tla2tools.jar` for [TLA+ tools v1.7.4](https://github.com/tlaplus/tlaplus/releases/tag/v1.7.4) and set `TLA2TOOLS` to its absolute path. Run the tools on a copy so generated files stay out of the checkout:

```sh
lab=$(mktemp -d)
cp examples/Pickup* "$lab/"
(
  cd "$lab"
  java -cp "$TLA2TOOLS" pcal.trans -nocfg Pickup.tla
  java -cp "$TLA2TOOLS" tlc2.TLC -workers 1 -config Pickup.cfg Pickup.tla
  # Intentional failure: Capacity is violated (nonzero exit).
  java -cp "$TLA2TOOLS" tlc2.TLC -workers 1 -config PickupBroken.cfg Pickup.tla
)
python3 examples/pickup.py --test
rustc --edition=2021 --test examples/pickup.rs -o /tmp/practical-pickup-test
/tmp/practical-pickup-test
```

The fixed configuration has 14 distinct reachable states. The negative control demonstrates two observations followed by two commits, leaving stock at −1. The two companion explorers sweep the finite graph and return a shortest failing trace; TLC may stop before discovering every broken state. These checks do not claim unbounded correctness, liveness, fairness, or behavior of a real transaction system.

The license covers the original companion, not the linked book or its supplementary resources.
