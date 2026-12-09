//! Model corresponding to Pickup.tla. Omits stuttering self-loops.
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct State {
    stock: i8,
    claimed: u8,
    pc: [u8; 2],
    seen: [bool; 2],
}

type Trace = Vec<&'static str>;
const INIT: State = State { stock: 1, claimed: 0, pc: [0; 2], seen: [false; 2] };
const ACTIONS: [[&str; 2]; 2] = [["Ada.Observe","Ada.Commit"], ["Bea.Observe","Bea.Commit"]];

fn capacity(s: State) -> bool {
    (0..=1).contains(&s.stock) && i32::from(s.stock) + s.claimed.count_ones() as i32 == 1
}

fn successors(state: State, broken: bool) -> impl Iterator<Item = (&'static str, State)> {
    (0..2).filter_map(move |i| {
        let phase = state.pc[i];
        let mut next = state;
        next.pc[i] += 1;
        match phase {
            0 => next.seen[i] = state.stock > 0,
            1 if state.seen[i] && (broken || state.stock > 0) => {
                next.stock -= 1;
                next.claimed |= 1 << i;
            }
            1 => {}
            _ => return None,
        }
        Some((ACTIONS[i][phase as usize], next))
    })
}

fn explore(broken: bool) -> (usize, Option<Trace>) {
    let mut queue = VecDeque::from([(INIT, Trace::new())]);
    let mut reached = HashSet::from([INIT]);
    let mut first_bad = None;
    while let Some((s, trace)) = queue.pop_front() {
        if first_bad.is_none() && !capacity(s) {
            first_bad = Some(trace.clone());
        }
        for (action, next) in successors(s, broken) {
            if reached.insert(next) {
                let mut next_trace = trace.clone();
                next_trace.push(action);
                queue.push_back((next, next_trace));
            }
        }
    }
    (reached.len(), first_bad)
}

fn main() {
    for broken in [false, true] {
        let (n, trace) = explore(broken);
        let name = if broken { "broken" } else { "fixed" };
        let outcome = trace.map_or_else(|| String::from("safe"), |t| t.join(" -> "));
        println!("{name}: {n} states; {outcome}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_model() {
        assert_eq!(explore(false), (14, None));
    }
    #[test]
    fn shortest_broken_model_trace() {
        assert_eq!(explore(true), (13, Some(vec![
            "Ada.Observe", "Bea.Observe", "Ada.Commit", "Bea.Commit"
        ])));
    }
}
