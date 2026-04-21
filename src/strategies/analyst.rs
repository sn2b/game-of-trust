use crate::game::Action;
use super::strategy::Strategy;

/// A strategy that probes the opponent for 5 rounds to identify their
/// behaviour, then plays the optimal counter-strategy.
///
/// Probe sequence: C, D, D, C, C
///
/// Expected opponent signatures (their 5 responses):
///   Cooperator  → C C C C C  →  exploit (always cheat)
///   Cheater     → D D D D D  →  always cheat
///   Copycat     → C C D D C  →  cooperate (mutual benefit)
///   Grudger     → C C D D D  →  always cheat (grudge already triggered)
///   Copykitten  → C C C D C  →  cheat every other round (exploit forgiveness)
///   Detective   → C C D C C  →  cooperate (they fall back to copycat)
///   Unknown     →  fallback to tit-for-tat

const PROBE: [Action; 5] = [
    Action::Cooperate,
    Action::Cheat,
    Action::Cheat,
    Action::Cooperate,
    Action::Cooperate,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpponentKind {
    Cooperator,
    Cheater,
    Copycat,
    Grudger,
    Copykitten,
    Detective,
    Unknown,
}

pub struct Analyst {
    kind: Option<OpponentKind>,
}

impl Analyst {
    pub fn new() -> Self {
        Analyst { kind: None }
    }

    fn classify(their: &[Action]) -> OpponentKind {
        use Action::*;
        if their.len() < 5 {
            return OpponentKind::Unknown;
        }
        let sig: Vec<Action> = their[..5].to_vec();
        match sig.as_slice() {
            [Cooperate, Cooperate, Cooperate, Cooperate, Cooperate] => OpponentKind::Cooperator,
            [Cheat, Cheat, Cheat, Cheat, Cheat]                   => OpponentKind::Cheater,
            [Cooperate, Cooperate, Cheat, Cheat, Cooperate]        => OpponentKind::Copycat,
            [Cooperate, Cooperate, Cheat, Cheat, Cheat]            => OpponentKind::Grudger,
            [Cooperate, Cooperate, Cooperate, Cheat, Cooperate]    => OpponentKind::Copykitten,
            [Cooperate, Cooperate, Cheat, Cooperate, Cooperate]    => OpponentKind::Detective,
            _ => OpponentKind::Unknown,
        }
    }
}

impl Strategy for Analyst {
    fn name(&self) -> &'static str { "Analyst" }

    fn next_move(&mut self, my_history: &[Action], their_history: &[Action]) -> Action {
        let round = my_history.len();

        // Probe phase
        if round < PROBE.len() {
            return PROBE[round];
        }

        // Classify once after probe
        if self.kind.is_none() {
            self.kind = Some(Self::classify(their_history));
        }

        match self.kind.unwrap() {
            // Always-cooperate opponent: exploit them
            OpponentKind::Cooperator => Action::Cheat,
            // Always-cheat or grudger (already triggered): minimise losses
            OpponentKind::Cheater | OpponentKind::Grudger => Action::Cheat,
            // Tit-for-tat variants: sustain mutual cooperation
            OpponentKind::Copycat | OpponentKind::Detective => Action::Cooperate,
            // Copykitten forgives a single cheat; exploit by alternating
            OpponentKind::Copykitten => {
                if round % 2 == 1 { Action::Cheat } else { Action::Cooperate }
            }
            // Fallback: tit-for-tat
            OpponentKind::Unknown => {
                their_history.last().cloned().unwrap_or(Action::Cooperate)
            }
        }
    }

    fn reset(&mut self) {
        self.kind = None;
    }
}

pub fn create() -> Box<dyn Strategy> { Box::new(Analyst::new()) }
