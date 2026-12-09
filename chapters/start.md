# Start here

A specification lets you make a design mistake small enough to inspect. First name the state that matters, then choose what can change in one step, and finally write a property that could fail even if every individual operation looks reasonable.

![Two buyers both observe stock, but checking the stock again at commit prevents a double claim.](../images/pickup.svg)

## Check the design before building it

The example models two buyers and one item. Each buyer observes whether stock is available, then commits in a separate step. A stale observation permits two claims. Rechecking stock inside the commit step makes the condition and update atomic in the model.

- [PlusCal model and generated TLA+](../examples/Pickup.tla)
- [Python state explorer](../examples/pickup.py)
- [Rust state explorer](../examples/pickup.rs)

Use the fixed configuration to see the reachable states; use the intentionally broken configuration to see a concrete counterexample. The successful run covers this finite model, not arbitrary inventories, price changes, retries, or the database implementation. A production design would need evidence that the assumed atomic commit really is atomic.

## Suggested reading order

Start with the lab and chapters 1–2 if PlusCal is new. Use chapters 3–4 when choosing model values or diagnosing traces. Read chapters 5–6 together to separate possible interleavings and fairness assumptions. Return to chapters 7–11 when designing an algorithm, refining a state machine, or formalizing rules that are still in flux. Appendix C relates the labels you write to the transition relation TLC checks.
