# C · Reading a PlusCal translation

## C.1 Read temporal formulas as behavior requirements

State predicates talk about one snapshot; temporal operators constrain a behavior. Always Safe rules out a bad state anywhere, while eventually Done asks for at least one future completion. A fairness clause may be needed to exclude behaviors that keep taking irrelevant steps or never leave a state.

## C.2 Recognize actions as state-pair predicates

An action relates current variables to their primed next-state values. If it updates one variable, state explicitly what happens to all others. For a simple increment, n′ = n + 1 constrains n but does not by itself keep another variable unchanged. Inspect the complete action when diagnosing a surprising next state.

## C.3 Map generated formulas back to labeled steps

A PlusCal translation builds a TLA+ initial condition and actions, often with program-counter state recording where each process can run. Read an action's program-counter guard to find its corresponding label. Labels are consequential: moving one can alter the atomicity boundary and introduce or remove a possible interleaving.

## C.4 Know when the algorithm notation obscures the model

PlusCal is helpful for process-oriented control flow, while direct TLA+ can be clearer when the design is naturally expressed as unordered transitions. Inspect generated actions and fairness before treating the pseudocode as an operational specification. The translator is not a compiler intended to produce a running service.

**Worked Q&A.** Workers check whether a flag is false and later set it true. If there is a separate atomic step between check and set, both may observe false before either writes. Grouping the check and set into one atomic modeled action eliminates that trace only if the implementation can uphold the same atomicity.
