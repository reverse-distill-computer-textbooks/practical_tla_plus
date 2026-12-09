"""BFS of the two-label Pickup model; the implicit self-loops are omitted."""
from collections import deque
import sys

INIT = (1, 0, (0, 0), (False, False))
BUYERS = ("Ada", "Bea")


def capacity(state):
    stock, claimed, _, _ = state
    return 0 <= stock <= 1 and stock + claimed.bit_count() == 1


def successors(state, broken):
    stock, claimed, pc, seen = state
    for i, who in enumerate(BUYERS):
        phase = pc[i]
        if phase == 2:
            continue
        new_pc = pc[:i] + (phase + 1,) + pc[i+1:]
        if phase == 0:
            new_seen = seen[:i] + (stock > 0,) + seen[i+1:]
            yield f"{who}.Observe", (stock, claimed, new_pc, new_seen)
        else:
            ok = seen[i] and (broken or stock > 0)
            yield f"{who}.Commit", (stock - ok, claimed | ((1 << i) if ok else 0),
                                    new_pc, seen)


def explore(broken):
    """Return all reachable states' count and the first shortest bad trace."""
    todo = deque([(INIT, ())])
    reached = {INIT}
    counterexample = None
    while todo:
        state, trace = todo.popleft()
        if counterexample is None and not capacity(state):
            counterexample = trace
        for action, next_state in successors(state, broken):
            if next_state not in reached:
                reached.add(next_state)
                todo.append((next_state, trace + (action,)))
    return len(reached), counterexample


def test():
    assert explore(False) == (14, None)
    n, trace = explore(True)
    assert n == 13
    assert trace == ("Ada.Observe", "Bea.Observe", "Ada.Commit", "Bea.Commit")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    for broken in (False, True):
        n, trace = explore(broken)
        outcome = "safe" if trace is None else " -> ".join(trace)
        print(f"{'broken' if broken else 'fixed'}: {n} states; {outcome}")
