# A · Logic and sets

## A.1 Combine state predicates

A proposition is a statement that is true or false under a given interpretation. Conjunction requires both sides, disjunction permits either or both, and implication forbids the antecedent being true with a false consequent. Use implication for conditional obligations; it does not assert that its antecedent occurs.

### A.1.1 Evaluate each connective in context

If ready is false and sent is false, ready ⇒ sent is true. This is vacuous truth, not evidence that the system made progress. Check a separate reachability or liveness condition when a rule could pass only because it never becomes relevant.

## A.2 Describe collections without an accidental order

Sets contain distinct members without positions. Use union to describe combined possibilities and intersection for the common ones; keep membership distinct from the subset relationship. If S contains the number 2, then 2 ∈ S and {2} ⊆ S make different assertions. Use a sequence or bag if order or duplicate counts matter.

## A.3 Quantify over the intended population

A universal quantifier asks whether every member satisfies a predicate; an existential quantifier asks for a witness. The scope and domain matter: every job has some worker does not imply some worker can handle every job. Write both quantifiers explicitly when modeling eligibility or assignment policies.

### A.3.1 Check empty domains and witness scope

For an empty pending set, “every pending request has an owner” is true, whereas “some pending request has an owner” is false. Test both empty and nonempty instances so the former cannot mask a missing assignment rule.

**Worked Q&A.** Workers P and Q handle only jobs p and q respectively. Can every job be assigned some eligible worker? Yes. Can one worker handle every job? No. Reversing the quantifiers strengthened the claim.
