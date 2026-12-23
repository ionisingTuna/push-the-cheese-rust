pub const PUSH_STEP: i16 = 15;
pub const GOAL_LINE: i16 = 208; // 480-wide reference field, minus half a 64-wide sprite.
pub const WIN_SCORE: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Red,
    Blue,
}

impl Side {
    fn index(self) -> usize {
        self as usize
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Red => "RED",
            Self::Blue => "BLUE",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Push,
    Goal(Side),
    Win(Side),
    Finished,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Voice {
    Nil,
    One,
    Two,
    OneAll,
    TwoAll,
    RedWins,
    BlueWins,
}

pub fn announcement(scores: [u8; 2]) -> (Voice, Option<Voice>) {
    use Voice::*;
    match scores {
        [3, _] => (RedWins, None),
        [_, 3] => (BlueWins, None),
        [1, 1] => (OneAll, None),
        [2, 2] => (TwoAll, None),
        [red, blue] => {
            let score_voice = |n| match n {
                1 => One,
                2 => Two,
                _ => Nil,
            };
            (score_voice(red), Some(score_voice(blue)))
        }
    }
}

#[derive(Debug, Default)]
pub struct Match {
    position: i16,
    scores: [u8; 2],
    winner: Option<Side>,
}

impl Match {
    pub fn position(&self) -> i16 {
        self.position
    }

    pub fn scores(&self) -> [u8; 2] {
        self.scores
    }

    pub fn winner(&self) -> Option<Side> {
        self.winner
    }

    pub fn push(&mut self, side: Side) -> Outcome {
        if self.winner.is_some() {
            return Outcome::Finished;
        }
        self.position += match side {
            Side::Red => PUSH_STEP,
            Side::Blue => -PUSH_STEP,
        };
        if self.position.abs() <= GOAL_LINE {
            return Outcome::Push;
        }
        self.position = 0;
        self.scores[side.index()] += 1;
        if self.scores[side.index()] == WIN_SCORE {
            self.winner = Some(side);
            return Outcome::Win(side);
        }
        Outcome::Goal(side)
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Outcome::*;
    use Side::*;
    use Voice::*;

    fn drive_to_goal(game: &mut Match, side: Side) -> Outcome {
        for _ in 0..13 {
            assert_eq!(game.push(side), Push);
        }
        assert!(game.position().abs() < GOAL_LINE);
        game.push(side)
    }

    #[test]
    fn equal_taps_cancel_and_cannot_score() {
        let mut game = Match::default();
        for _ in 0..200 {
            assert_eq!(game.push(Red), Push);
            assert_eq!(game.position(), 15);
            assert_eq!(game.push(Blue), Push);
            assert_eq!(game.position(), 0);
        }
        assert_eq!(game.scores(), [0, 0]);
    }

    #[test]
    fn each_team_scores_through_opponents_edge_and_recentres() {
        let mut game = Match::default();
        assert_eq!(drive_to_goal(&mut game, Blue), Goal(Blue));
        assert_eq!(game.position(), 0);
        assert_eq!(game.scores(), [0, 1]);
        assert_eq!(drive_to_goal(&mut game, Red), Goal(Red));
        assert_eq!(game.position(), 0);
        assert_eq!(game.scores(), [1, 1]);
    }

    #[test]
    fn crossing_is_strict_not_inclusive() {
        let mut game = Match {
            position: GOAL_LINE - PUSH_STEP,
            ..Match::default()
        };
        assert_eq!(game.push(Red), Push);
        assert_eq!(game.position(), GOAL_LINE);
        assert_eq!(game.push(Red), Goal(Red));
    }

    #[test]
    fn three_wins_and_inputs_cannot_change_final_score() {
        for side in [Red, Blue] {
            let mut game = Match::default();
            assert_eq!(drive_to_goal(&mut game, side), Goal(side));
            assert_eq!(drive_to_goal(&mut game, side), Goal(side));
            assert_eq!(drive_to_goal(&mut game, side), Win(side));
            assert_eq!(game.winner(), Some(side));
            let score = game.scores();
            for _ in 0..20 {
                assert_eq!(game.push(Red), Finished);
                assert_eq!(game.push(Blue), Finished);
            }
            assert_eq!(game.scores(), score);
            game.reset();
            assert_eq!(game.scores(), [0, 0]);
            assert_eq!(game.position(), 0);
            assert_eq!(game.winner(), None);
        }
    }

    #[test]
    fn announces_red_before_blue_or_uses_tie_or_victory_line() {
        assert_eq!(announcement([1, 0]), (One, Some(Nil)));
        assert_eq!(announcement([0, 2]), (Nil, Some(Two)));
        assert_eq!(announcement([2, 1]), (Two, Some(One)));
        assert_eq!(announcement([1, 1]), (OneAll, None));
        assert_eq!(announcement([2, 2]), (TwoAll, None));
        assert_eq!(announcement([3, 2]), (RedWins, None));
        assert_eq!(announcement([2, 3]), (BlueWins, None));
    }
}
