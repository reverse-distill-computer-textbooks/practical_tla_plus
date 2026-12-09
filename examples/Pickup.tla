------------------------------- MODULE Pickup -------------------------------
EXTENDS Integers, FiniteSets

CONSTANT Broken
Buyers == {"Ada", "Bea"}

(*
--algorithm Pickup
variables stock = 1, claimed = {};
process buyer \in Buyers
variables sawAvailable = FALSE;
begin
Observe:
  sawAvailable := stock > 0;
Commit:
  if sawAvailable /\ (Broken \/ stock > 0) then
    stock := stock - 1;
    claimed := claimed \cup {self};
  end if;
end process;
end algorithm;
*)
\* BEGIN TRANSLATION (chksum(pcal) = "ac219fc" /\ chksum(tla) = "15831251")
VARIABLES stock, claimed, pc, sawAvailable

vars == << stock, claimed, pc, sawAvailable >>

ProcSet == (Buyers)

Init == (* Global variables *)
        /\ stock = 1
        /\ claimed = {}
        (* Process buyer *)
        /\ sawAvailable = [self \in Buyers |-> FALSE]
        /\ pc = [self \in ProcSet |-> "Observe"]

Observe(self) == /\ pc[self] = "Observe"
                 /\ sawAvailable' = [sawAvailable EXCEPT ![self] = stock > 0]
                 /\ pc' = [pc EXCEPT ![self] = "Commit"]
                 /\ UNCHANGED << stock, claimed >>

Commit(self) == /\ pc[self] = "Commit"
                /\ IF sawAvailable[self] /\ (Broken \/ stock > 0)
                      THEN /\ stock' = stock - 1
                           /\ claimed' = (claimed \cup {self})
                      ELSE /\ TRUE
                           /\ UNCHANGED << stock, claimed >>
                /\ pc' = [pc EXCEPT ![self] = "Done"]
                /\ UNCHANGED sawAvailable

buyer(self) == Observe(self) \/ Commit(self)

(* Allow infinite stuttering to prevent deadlock on termination. *)
Terminating == /\ \A self \in ProcSet: pc[self] = "Done"
               /\ UNCHANGED vars

Next == (\E self \in Buyers: buyer(self))
           \/ Terminating

Spec == Init /\ [][Next]_vars

Termination == <>(\A self \in ProcSet: pc[self] = "Done")

\* END TRANSLATION

Capacity ==
  /\ stock \in 0..1
  /\ claimed \subseteq Buyers
  /\ stock + Cardinality(claimed) = 1
=============================================================================
