# B · Model utility modules

## What belongs in a reusable module

An auxiliary module is a good home for operators that describe properties shared by several specifications. Keep each operator focused on a model concept and separate that concept from tooling-specific reporting. The book's PT utility module belongs to the book's model-support ecosystem; verify what the model expects to import instead of assuming a matching module is included in all installations.

## A tiny original predicate

For a function ownerBySlot with a domain equal to slots, define a model-level predicate saying that no two distinct slots have the same nonempty owner:

```tla
UniqueAssignedOwners(ownerBySlot, slots, unassigned) ==
  \A s \in slots :
    \A t \in slots :
      (s # t /\ ownerBySlot[s] # unassigned) =>
        ownerBySlot[s] # ownerBySlot[t]
```

The caller must choose a sentinel not used as an actual owner and ensure indexed slots are in the function's domain. Use a helper like this when many invariants need the same precise interpretation. Do not use it where one owner may legitimately occupy multiple slots, such as a reservation that explicitly spans two rooms.

**Worked Q&A.** If slots 1 and 2 both map to the sentinel, does the predicate fail? No, the antecedent excludes unassigned slots. If both map to Alice, it fails for the pair of distinct slots.
